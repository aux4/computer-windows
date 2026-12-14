#### Description

Brings an app's main window to the front (always foreground). It restores the window if it is minimized.

With `--format interactive`, successful actions on an app include the updated `state` when available. If `stateNote` appears, inspect the app before continuing. Use `--format json` for the original receipt.

#### Usage

```bash
aux4 computer win app focus <app>
```

--app        Application: exe name, window title or pid

#### Example

```bash
aux4 computer win app focus notepad
```

```json
{"focused":"notepad","mode":"foreground","pid":4120,"success":true}
```
