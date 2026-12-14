# aux4 computer win mouse cursor

## reading the cursor

### should report x and y as numbers

```execute
aux4 computer win mouse cursor | jq -c '[(.x | type), (.y | type)]'
```

```expect
["number","number"]
```

# aux4 computer win mouse cursor

## should show help for cursor

```execute
aux4 computer win mouse cursor --help | head -n 1
```

```expect
cursor
```
