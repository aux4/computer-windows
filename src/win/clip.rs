// Win32 clipboard, text (CF_UNICODETEXT) and screenshots (CF_DIB).

use super::*;
use windows::Win32::Foundation::{HANDLE, HGLOBAL};
use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE};

const CF_UNICODETEXT: u32 = 13;

fn open(owner: Option<HWND>) -> Result<(), String> {
    for _ in 0..20 {
        if unsafe { OpenClipboard(owner) }.is_ok() {
            return Ok(());
        }
        sleep_ms(25);
    }
    Err("Could not open the clipboard (another app is holding it)".into())
}

pub fn read() -> Result<String, String> {
    open(None)?;
    let r = unsafe {
        match GetClipboardData(CF_UNICODETEXT) {
            Ok(h) if !h.0.is_null() => {
                let g = HGLOBAL(h.0);
                let p = GlobalLock(g) as *const u16;
                if p.is_null() {
                    Ok(String::new())
                } else {
                    let max = GlobalSize(g) / 2;
                    let mut len = 0usize;
                    while len < max && *p.add(len) != 0 {
                        len += 1;
                    }
                    let s = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
                    let _ = GlobalUnlock(g);
                    Ok(s)
                }
            }
            _ => Ok(String::new()),
        }
    };
    unsafe {
        let _ = CloseClipboard();
    }
    r
}

pub fn write(text: &str) -> Result<(), String> {
    let data: Vec<u8> = text.encode_utf16().chain(std::iter::once(0)).flat_map(u16::to_le_bytes).collect();
    write_data(CF_UNICODETEXT, &[], &data)
}

// A top-down 32-bit DIB has a BITMAPINFOHEADER followed by BGRA rows.
pub fn write_image(img: &super::capture::Image) -> Result<(), String> {
    const CF_DIB: u32 = 8;
    let mut header = [0u8; 40];
    header[..4].copy_from_slice(&40u32.to_le_bytes());
    header[4..8].copy_from_slice(&img.width.to_le_bytes());
    header[8..12].copy_from_slice(&(-(img.height as i32)).to_le_bytes());
    header[12] = 1;
    header[14] = 32;
    write_data(CF_DIB, &header, &img.bgra)
}

// EmptyClipboard needs an owner window. Transfer the allocation only on success.
fn write_data(format: u32, header: &[u8], data: &[u8]) -> Result<(), String> {
    use windows::core::w;
    use windows::Win32::Foundation::GlobalFree;
    unsafe {
        let owner = CreateWindowExW(WS_EX_TOOLWINDOW, w!("STATIC"), w!(""), WS_POPUP,
            0, 0, 0, 0, None, None, None, None).map_err(|e| e.to_string())?;
        let result = (|| {
            let g = GlobalAlloc(GMEM_MOVEABLE, header.len() + data.len()).map_err(|e| e.to_string())?;
            let p = GlobalLock(g) as *mut u8;
            if p.is_null() {
                let _ = GlobalFree(Some(g));
                return Err("Cannot allocate clipboard data".to_string());
            }
            std::ptr::copy_nonoverlapping(header.as_ptr(), p, header.len());
            std::ptr::copy_nonoverlapping(data.as_ptr(), p.add(header.len()), data.len());
            let _ = GlobalUnlock(g);
            let result = open(Some(owner)).and_then(|_| {
                let r = EmptyClipboard().and_then(|_| SetClipboardData(format, Some(HANDLE(g.0))));
                let _ = CloseClipboard();
                r.map_err(|e| e.to_string())
            });
            if result.is_err() { let _ = GlobalFree(Some(g)); }
            result.map(|_| ()).map_err(|e| format!("Cannot write clipboard: {}", e))
        })();
        let _ = DestroyWindow(owner);
        result
    }
}
