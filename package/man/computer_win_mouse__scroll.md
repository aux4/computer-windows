#### Description

Scrolls at a point of an app (`--x`/`--y` relative to its window with `--app`; the window's center by default). In the background it uses the UI Automation Scroll pattern of the scrollable element there (one small increment per ~40 px of `--dy`/`--dx`) or posts a wheel message to the control; `vertical`/`horizontal` report the new position (0–1). Positive `--dy` scrolls down. Pass negative values with `=`: `--dy=-200`.

With `--format interactive`, successful actions on an app include the updated `state` when available. If `stateNote` appears, inspect the app before continuing. The platform command defaults to a JSON receipt.

With no target, `mouse scroll` sends a wheel event at the current mouse position without moving the pointer.
It scrolls down by about 200 pixels. Use `--direction up` to reverse it or `--direction down --dy 400` to set the distance.
An explicit direction uses the magnitude of `--dy`. A horizontal-only `--dx` keeps vertical movement at zero.
Pass `--app`, coordinates, or `--mode background` for app-targeted scrolling.

#### Usage

```bash
aux4 computer win mouse scroll [--direction up|down] [--x <x> --y <y>] [--dx 0] [--dy 0] [--app <name>] [--format interactive|json]
```

--x          X coordinate to scroll at: relative to the app's window with --app, screen logical pixels without
--y          Y coordinate to scroll at: relative to the app's window with --app, screen logical pixels without
--dx         Horizontal scroll delta in pixels (default: 0)
--dy         Vertical scroll delta in pixels (default: 0)
--app        App to scroll (default: the foreground app)
--mode     auto (default): act in the background, fall back to real input only if that isn't possible (then put the cursor and the foreground window back); background: never fall back (error instead); foreground: always use real input

#### Example

```bash
aux4 computer win mouse scroll
aux4 computer win mouse scroll --direction up
aux4 computer win mouse scroll --direction down --dy 400
```

```bash
aux4 computer win mouse scroll --app notepad --dy=-400
```

```json
{"app":"notepad","dx":0,"dy":-400,"horizontal":0,"method":"ScrollPattern","mode":"background","screen":{"x":440,"y":330},"vertical":0}
```

#### Action feedback

Use `--feedback auto|changes|state|screen|none` to select feedback. Screen saves a temporary PNG. Add `--stable 300ms` to wait for a quiet accessibility view with auto, changes or state.

Use `--expect-text` and/or `--expect-role`, or `--expect-dialog true|false`, with an optional `--timeout 5s`. Check `executed`, `changed`, `verified` and `elapsed` in the receipt. Failed verification exits nonzero after the action. Inspect before retrying.
