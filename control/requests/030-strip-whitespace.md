# 030: trimming whitespace from a `str` (`strip`)

**Hit by:** `examples/report`. **Tier: B**.

CSV-like text often has spaces around fields (`east,gadget, 5,1999`).
`parse_int(" 5")` is `None` by JC-010 (no spaces), so such a line is
skipped as "not a whole number", and there is no way to tolerate the space:
a `str` can't be trimmed, and without indexing or slicing a hand-written
`strip` is not possible either (`chars` gives characters, but rebuilding the
string from them needs a loop and a leading/trailing scan).

Wanted:

```python
units = parse_int(strip(units_text)) except: ...
```

`strip(s: str) -> str` (Unicode whitespace at both ends, as Python's
`s.strip()`), possibly with `lstrip`/`rstrip`. The example prints the line as
skipped for now, which is honest but unfriendly.

## Decided: JC-013

`strip(s: str) -> str` added (`docs/judgment-calls.md` JC-013). Task 030.
