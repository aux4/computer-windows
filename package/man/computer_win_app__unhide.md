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
