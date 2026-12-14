#### Description

Read the current dialog, buttons and fields. Read the dialog and its available buttons. The dialog field is null when no dialog is open.

#### Usage

```bash
aux4 computer win dialog read [--app <value>]
```

- `--app`  App to check: exe name, window title or pid (default: the foreground app, then system alerts).

#### Example

```bash
aux4 computer win dialog read --app Editor
```
