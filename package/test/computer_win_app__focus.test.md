# aux4 computer win app focus

## dry run

### should always be foreground

```execute
AUX4_COMPUTER_DRY_RUN=1 aux4 computer win app focus notepad
```

```expect:json
{
  "dryRun": true,
  "focused": "notepad",
  "mode": "foreground",
  "success": true
}
```
