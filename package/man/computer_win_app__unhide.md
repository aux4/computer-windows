#### Description

Restores an app's minimized windows without activating them.

With `--format interactive`, successful actions on an app include the updated `state` when available. If `stateNote` appears, inspect the app before continuing. Use `--format json` for the original receipt.

#### Usage

```bash
aux4 computer win app unhide <app>
```

--app        Application exe name, window title or pid

#### Example

```bash
aux4 computer win app unhide notepad
```

```json
{"app":"notepad","before":{"hidden":true},"changed":true,"hidden":false,"method":"ShowWindow(SW_SHOWNOACTIVATE)","mode":"background","pid":4120}
```

#### Action feedback

Use `--feedback auto|changes|state|screen|none` to select feedback. Screen saves a temporary PNG. Add `--stable 300ms` to wait for a quiet accessibility view with auto, changes or state.

Use `--expect-text` and/or `--expect-role`, or `--expect-dialog true|false`, with an optional `--timeout 5s`. Check `executed`, `changed`, `verified` and `elapsed` in the receipt. Failed verification exits nonzero after the action. Inspect before retrying.
