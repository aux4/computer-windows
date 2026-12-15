#### Description

Types unicode text (emoji and non-ASCII included) into the app's focused text field. In the background it writes through the control's own messages for Win32 text fields (Notepad, dialog fields: `method: EM_REPLACESEL`, a real, undoable edit that marks the document modified) or posts the characters to other native controls (`WM_CHAR`); otherwise it falls back to real keystrokes (`SendInput`). `--delay` waits before typing.

With `--format interactive`, successful actions on an app include the updated `state` when available. If `stateNote` appears, inspect the app before continuing. Use `--format json` for the original receipt.

#### Usage

```bash
aux4 computer win keyboard type <text> [--app <name>] [--delay 0] [--format interactive|json]
```

--text       Text to type
--delay      Milliseconds to wait before typing (e.g. for a panel to appear) (default: 0)
--app        App to type into (default: the foreground app)
--mode     auto (default): act in the background, fall back to real input only if that isn't possible (then put the cursor and the foreground window back); background: never fall back (error instead); foreground: always use real input

#### Example

```bash
aux4 computer win keyboard type "Hello from aux4" --app notepad
```

```json
{"app":"notepad","element":{"label":"Text Editor","ref":"0.0","role":"Edit"},"method":"EM_REPLACESEL","mode":"background","typed":15}
```

#### Action feedback

Use `--feedback auto|changes|state|screen|none` to select feedback. Screen saves a temporary PNG. Add `--stable 300ms` to wait for a quiet accessibility view with auto, changes or state.

Use `--expect-text` and/or `--expect-role`, or `--expect-dialog true|false`, with an optional `--timeout 5s`. Check `executed`, `changed`, `verified` and `elapsed` in the receipt. Failed verification exits nonzero after the action. Inspect before retrying.
