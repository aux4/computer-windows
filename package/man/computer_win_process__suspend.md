#### Description

Pause the selected process. Resume it with `process resume`. This leaves the automation stop switch unchanged.

#### Usage

```bash
aux4 computer win process suspend --pid <value>
```

- `--pid`  Explicit positive process ID.

#### Example

```bash
aux4 computer win process suspend --pid 1234
```
