#### Description

Choose a menu item by path. Use the full menu path from `menu list`. This action respects the stop switch.

#### Usage

```bash
aux4 computer win menu click [--app <value>] --path <value> [--depth <value>] [--mode <value>] [--format <value>]
```

- `--app`  App whose menu bar to use: exe name, window title or pid (default: the foreground app).
- `--path`  Menu item path, for example File > Save.
- `--depth`  Menu levels to list: 1 = menu titles, 2 = their items (default), 3+ = submenus.
- `--mode`  auto (default): act in the background, fall back to real input only if that isn't possible; background: never fall back (error instead); foreground: always use real input.
- `--format`  Return JSON directly or use interactive to include updated controls.

#### Example

```bash
aux4 computer win menu click --app Editor --path "File > Save"
```

#### Action feedback

Use `--feedback auto|changes|state|screen|none` to select feedback. Screen saves a temporary PNG. Add `--stable 300ms` to wait for a quiet accessibility view with auto, changes or state.

Use `--expect-text` and/or `--expect-role`, or `--expect-dialog true|false`, with an optional `--timeout 5s`. Check `executed`, `changed`, `verified` and `elapsed` in the receipt. Failed verification exits nonzero after the action. Inspect before retrying.
