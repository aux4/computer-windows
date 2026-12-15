#### Description

Clipboard commands (text): `copy`, `paste`, `clipboard read`.

Use `write --file` and `read --output` for UTF-8 or PNG files. Watch reports changes without exposing contents. Write and clear respect the stop switch.

#### Usage

```bash
aux4 computer win clipboard <copy|paste|read|formats|clear|watch|write> [flags]
```

#### Example

```bash
aux4 computer win clipboard read
```

```json
{"text":"hello"}
```
