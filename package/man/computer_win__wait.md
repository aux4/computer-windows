#### Description

Blocks until text or an element appears — checking the app's UI Automation tree first, then its window's pixels with OCR when the tree has no match — or, with `--app` alone, until the app has an on-screen window. `--gone true` waits until it's no longer there. It returns as soon as the condition holds with how long it `waited`, the `source` that saw it (`ax`, `screen ocr` or `app`) and the same `matches` as `element find`/`screen ocr`. Text matching ignores case, whitespace and commas.

On timeout it exits 1 with a JSON error naming the condition and `lastSeen` (the first texts from UI Automation and OCR, and whether the app was running). It always stops at `--timeout` and never moves the cursor or activates anything.

#### Usage

```bash
aux4 computer win wait [--text <text>] [--role Button] [--app <name>] [--gone true] [--source auto|ax|ocr] [--timeout 10s] [--interval 500ms]
```

--text       Text to wait for in element names/values or on the pixels (ignores case, whitespace and commas, so 1792 matches 1,792)
--role       Only elements with this UI Automation control type, e.g. Button; UI Automation only (macOS names like AXButton are accepted)
--app        App to watch (defaults to the foreground app / the main display); alone, wait until it is running with an on-screen window
--gone       true: wait until the text, element or app window is no longer there (default: false)
--source     auto (default): UI Automation first, OCR of the app window (or screen) when it has no match; ax (UI Automation) or ocr: only that one (default: auto)
--timeout    How long to wait before failing, e.g. 500ms, 10s, 2m (default: 10s)
--interval   Pause between checks, e.g. 250ms, 1s (checks never overlap) (default: 500ms)

#### Example

```bash
aux4 computer win wait --app Calculator --text 1792
```

```json
{"app":"Calculator","matches":[{"automationId":"CalculatorResults","center":{"x":516,"y":290},"enabled":true,"focused":false,"frame":{"height":40,"width":220,"x":406,"y":270},"label":"Display is 1,792","ref":"0.2.1","role":"Text","value":"","windowCenter":{"x":114,"y":67}}],"source":"ax","waited":1.62}
```

#### Waiting for a change or a stable view

```bash
aux4 computer wait --app Editor --change true --stable 500ms --timeout 10s
aux4 computer wait --app Editor --dialog true
aux4 computer wait --app Editor --focus true
aux4 computer wait --app Editor --element 0.3 --enabled true --value Ready
aux4 computer watch --app Editor --interval 250ms --timeout 30s
aux4 computer screen watch --region 10,20,400,300 --limit 1 --timeout 5s
```

The first sample sets the baseline. `--stable` alone can succeed without any change. Add `--change true` to require a transition first. Text, role and disappearance checks still use the provider’s native wait. Run them separately from change checks.

A watch emits one JSON object per change. Events include `element.changed`, `element.added`, `element.removed`, `dialog.opened`, `dialog.closed`, `focused.changed`, `windows.changed` and `screen.changed`. Screen observation compares captured PNGs, returns hashes and removes each temporary image. Use `screen capture` for the actual pixels. A fixed region uses display coordinates and cannot be combined with an app. Sampling can miss brief changes between observations.
