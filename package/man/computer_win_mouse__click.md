#### Description

Click at screen coordinates or coordinates relative to an app window. Coordinates are screen points, or window-relative with `--app`. Use `--count 2` for a double-click or `--button right` for a secondary click. Use `element click` for an accessibility reference.

#### Usage

```bash
aux4 computer win mouse click [--x <value>] [--y <value>] [--button <value>] [--count <value>] [--app <value>] [--mode <value>] [--format <value>]
```

- `--x`  X coordinate: relative to the app's window with --app (same as 'screen capture --app'), screen logical pixels without.
- `--y`  Y coordinate: relative to the app's window with --app (same as 'screen capture --app'), screen logical pixels without.
- `--button`  left or right.
- `--count`  Click count (2 for double-click).
- `--app`  Target app; x/y become relative to its window (default: the foreground app, screen logical pixels).
- `--mode`  auto (default): act in the background, fall back to real input only if that isn't possible; background: never fall back (error instead); foreground: always use real input.
- `--format`  Return JSON directly or use interactive to include updated controls.

#### Example

```bash
aux4 computer win mouse click --x 100 --y 200
```
