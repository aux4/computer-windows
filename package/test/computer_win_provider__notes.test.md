# aux4 computer win provider notes

## printing the notes

### should start with the Windows heading

```execute
aux4 computer win provider notes | head -1
```

```expect
## Windows (aux4 computer win)
```

### should explain UIPI

```execute
aux4 computer win provider notes | grep -c 'Elevation (UIPI)'
```

```expect
1
```
