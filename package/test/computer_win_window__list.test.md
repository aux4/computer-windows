# aux4 computer win window list

## an app that isn't running

### should fail with a JSON error

```execute
aux4 computer win window list ThisAppDoesNotExist12345
```

```error
{"error":"App not running: ThisAppDoesNotExist12345"}
```


# aux4 computer win window list

## listing windows

### should list windows with app, title, pid and frame

```execute
aux4 computer win window list | jq -r '(.windows | type) == "array" and all(.windows[]; (.app | type) == "string" and (.title | type) == "string" and (.pid | type) == "number" and ([.frame.x, .frame.y, .frame.width, .frame.height] | map(type) | unique) == ["number"])'
```

```expect
true
```
