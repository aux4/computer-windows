# aux4 computer win mouse drag

## dragging

### should require all four coordinates

```execute
AUX4_COMPUTER_DRY_RUN=1 aux4 computer win mouse drag --x 1 --y 2 --toX 3
```

```error
{"error":"--x, --y, --toX and --toY are required"}
```

### should report from and to

```execute
AUX4_COMPUTER_DRY_RUN=1 aux4 computer win mouse drag --x 10 --y 20 --toX 30 --toY 40 | jq -c '{from, to, mode}'
```

```expect
{"from":{"x":10,"y":20},"to":{"x":30,"y":40},"mode":"foreground"}
```

# aux4 computer win mouse drag

## should route drag to the platform in dry-run mode

```execute
AUX4_COMPUTER_DRY_RUN=1 aux4 computer win mouse drag --x 10 --y 20 --toX 100 --toY 200 | jq '.from.x == 10 and .from.y == 20 and .to.x == 100 and .to.y == 200'
```

```expect
true
```
