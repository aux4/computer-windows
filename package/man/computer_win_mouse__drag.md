#### Description

Drags the mouse with the left button from one screen point to another (logical pixels), in small steps. It is always real input.

With `--format interactive`, successful actions on an app include the updated `state` when available. If `stateNote` appears, inspect the app before continuing. Use `--format json` for the original receipt.

#### Usage

```bash
aux4 computer win mouse drag --x <x> --y <y> --toX <x> --toY <y>
```

--x          Start X coordinate
--y          Start Y coordinate
--toX        End X coordinate
--toY        End Y coordinate

#### Example

```bash
aux4 computer win mouse drag --x 100 --y 200 --toX 400 --toY 200
```

```json
{"from":{"x":100,"y":200},"mode":"foreground","to":{"x":400,"y":200}}
```

#### Action feedback

Use `--feedback auto|changes|state|screen|none` to select feedback. Screen saves a temporary PNG. Add `--stable 300ms` to wait for a quiet accessibility view with auto, changes or state.

Use `--duration 500ms` for timed movement.

Use `--path points.json` instead of coordinates for a path such as `[{"x":10,"y":20},{"x":30,"y":40}]`.

Use `--expect-text` and/or `--expect-role`, or `--expect-dialog true|false`, with an optional `--timeout 5s`. Check `executed`, `changed`, `verified` and `elapsed` in the receipt. Failed verification exits nonzero after the action. Inspect before retrying.
