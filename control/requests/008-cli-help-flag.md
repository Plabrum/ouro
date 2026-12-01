# 008: `ouro fmt --help` tries to read a file named `--help`

**Hit by:** task 008, looking up `fmt`'s options.
**Tier: bug** (CLI, cosmetic).

## Reproduction

```
$ ouro fmt --help
error: can't read `--help`: No such file or directory (os error 2)
```

exit code 2. `ouro --help` prints the usage correctly.

## Expected

`ouro <command> --help` (and `-h`) print the usage, as `ouro --help` does.
More generally, an unknown argument starting with `-` should be "unknown
option `--x`", not a missing file.

## Controller triage

**Bug, accepted.** Fixed in task 016.
