#### Description

Pastes the clipboard into the app's focused text field: in the background with the field's own paste (`WM_PASTE`) or by inserting the text, falling back to a real ctrl+v. With `--text`, that text is put on the clipboard first.

With `--format interactive`, successful actions on an app include the updated `state` when available. If `stateNote` appears, inspect the app before continuing. Use `--format json` for the original receipt.

#### Usage

```bash
aux4 computer win clipboard paste [--text <text>] [--app <name>] [--format interactive|json]
```

--text       Text to put on the clipboard before pasting; omit to paste the current clipboard contents
--app        App to paste into (default: the foreground app)
--mode     auto (default): act in the background, fall back to real input only if that isn't possible (then put the cursor and the foreground window back); background: never fall back (error instead); foreground: always use real input

#### Example

```bash
aux4 computer win clipboard paste --text " pasted" --app notepad
```

```json
{"app":"notepad","element":{"label":"Text Editor","ref":"0.0","role":"Edit"},"method":"WM_PASTE","mode":"background","pasted":" pasted"}
```

#### Action feedback

Use `--feedback auto|changes|state|screen|none` to select feedback. Screen saves a temporary PNG. Add `--stable 300ms` to wait for a quiet accessibility view with auto, changes or state.

Use `--expect-text` and/or `--expect-role`, or `--expect-dialog true|false`, with an optional `--timeout 5s`. Check `executed`, `changed`, `verified` and `elapsed` in the receipt. Failed verification exits nonzero after the action. Inspect before retrying.
