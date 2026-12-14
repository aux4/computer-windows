#### Description

Press an element using its current accessibility reference. Use a fresh element reference from `state` or `element find`. Use `mouse click` for coordinates.

#### Usage

```bash
aux4 computer win element click [--button <value>] [--count <value>] [--element <value>] [--app <value>] [--mode <value>] [--format <value>]
```

- `--button`  left or right.
- `--count`  Click count (2 for double-click).
- `--element`  Current element reference from state, element read or element find.
- `--app`  Target app, defaulting to the frontmost app.
- `--mode`  auto (default): act in the background, fall back to real input only if that isn't possible; background: never fall back (error instead); foreground: always use real input.
- `--format`  Return JSON directly or use interactive to include updated controls.

#### Example

```bash
aux4 computer win element click --app Editor --element 0.1
```
