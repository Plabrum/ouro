# 035: no string repetition

**Hit by:** `examples/grades` (histogram bars). **Tier: C**.

Wanted: `"#" * n`. The compiler says string repetition isn't supported.

Wrote instead (5 lines, recursive):

```python
def hashes(n: int) -> str:
    if n == 0:
        return ""
    return "#" + hashes(n - 1)
```

## Triage (JC-018)

Build. `str * int` and `int * str` give the repeated `str`; a count of zero or
less gives `""`; an oversized result is the accepted out-of-memory failure.
Other `*` combinations stay type errors. This meets JC-003's revisit trigger
(a runtime-computed count). Details in `docs/judgment-calls.md` JC-018.
Afterwards drop `hashes` from `examples/grades`.
