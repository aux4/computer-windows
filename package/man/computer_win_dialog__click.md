#### Description

Press a dialog button by title. Choose a button title returned by `dialog read`. Check the result before repeating an action.

#### Usage

```bash
aux4 computer win dialog click [--app <value>] --button <value> [--mode <value>] [--format <value>]
```

- `--app`  App to check: exe name, window title or pid (default: the foreground app, then system alerts).
- `--button`  Button title.
- `--mode`  auto (default): act in the background, fall back to real input only if that isn't possible; background: never fall back (error instead); foreground: always use real input.
- `--format`  Return JSON directly or use interactive to include updated controls.

#### Example

```bash
aux4 computer win dialog click --app Editor --button "Cancel"
```
