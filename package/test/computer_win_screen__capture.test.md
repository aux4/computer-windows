# aux4 computer win screen capture

## validation

### should reject an invalid display

```execute
aux4 computer win screen capture --display one
```

```error
{"error":"Invalid display index: one"}
```

### should reject invalid roles

```execute
aux4 computer win screen capture --annotate true --roles some
```

```error
{"error":"Invalid --roles 'some': use actionable or all"}
```

## without a desktop

### should error with guidance

```execute
AUX4_COMPUTER_DENY_PERMISSIONS=1 aux4 computer win screen capture
```

```error:partial
Permission not granted*?
```

## region and clipboard

### should reject an empty rectangle

```execute
aux4 computer win screen capture --region 0,0,0,10
```

```error:partial
Invalid --region*?
```

### should plan a clipboard capture without writing

```execute
AUX4_COMPUTER_DRY_RUN=1 aux4 computer win screen capture --clipboard true --region 10,20,30,40
```

```expect:json
{
  "clipboard": true,
  "dryRun": true
}
```

### should block clipboard changes while stopped

```execute
AUX4_COMPUTER_STOP=1 aux4 computer win screen capture --clipboard true 2>&1 | jq .stopped
```

```expect
true
```
