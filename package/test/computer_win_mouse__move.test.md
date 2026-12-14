# aux4 computer win mouse move

## moving the cursor

### should require x and y

```execute
AUX4_COMPUTER_DRY_RUN=1 aux4 computer win mouse move --x 10
```

```error
{"error":"--x and --y are required"}
```

### should always be foreground

```execute
AUX4_COMPUTER_DRY_RUN=1 aux4 computer win mouse move --x 10 --y 20
```

```expect:json
{
  "dryRun": true,
  "mode": "foreground",
  "x": 10,
  "y": 20
}
```

# aux4 computer win mouse move

## should route move to the platform in dry-run mode

```execute
AUX4_COMPUTER_DRY_RUN=1 aux4 computer win mouse move --x 100 --y 200 | jq '.x == 100 and .y == 200 and .mode == "foreground"'
```

```expect
true
```
