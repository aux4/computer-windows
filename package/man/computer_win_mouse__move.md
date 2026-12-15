#### Description

Moves the mouse cursor to screen coordinates (logical pixels). It is always real input.

With `--format interactive`, successful actions on an app include the updated `state` when available. If `stateNote` appears, inspect the app before continuing. Use `--format json` for the original receipt.

#### Usage

```bash
aux4 computer win mouse move --x <x> --y <y>
```

--x          X coordinate in screen logical pixels
--y          Y coordinate in screen logical pixels

#### Example

```bash
aux4 computer win mouse move --x 500 --y 300
```

```json
{"mode":"foreground","x":500,"y":300}
```

#### Action feedback

Use `--feedback auto|changes|state|screen|none` to select feedback. Screen saves a temporary PNG. Add `--stable 300ms` to wait for a quiet accessibility view with auto, changes or state.

Use `--duration 500ms` for timed movement.

Use `--expect-text` and/or `--expect-role`, or `--expect-dialog true|false`, with an optional `--timeout 5s`. Check `executed`, `changed`, `verified` and `elapsed` in the receipt. Failed verification exits nonzero after the action. Inspect before retrying.
