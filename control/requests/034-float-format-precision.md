# 034: no way to print a float with one decimal place

**Hit by:** `examples/grades`. **Tier: B**.

Wanted: `f"{average:>8.1f}"` and `f"{mean:.1f}"`. The compiler rejects it
("precision (`.2f`) isn't supported yet").

Wrote instead: no floats at all. `Student` keeps the integer `total`;
`average_tenths(total, count)` rounds half up with integer arithmetic
(`(20 * total + count) // (2 * count)`) and `tenths(v)` formats it as
`f"{v // 10}.{v % 10}"` (about 8 lines). It works because averages are
non-negative; a negative or float-valued quantity would need more. Anyone
averaging with `float` has no way to show the result.

## Triage (JC-017)

Build. Add `.Nf` (float only, `N` in 0..=100) to the f-string spec subset,
output identical to Python (exact binary value, ties to even; `nan`/`inf`
lowercase; `-0.0` keeps its sign). Full grammar, edge cases and error
wording are in `docs/judgment-calls.md` JC-017. Afterwards simplify
`examples/grades` to use floats.
