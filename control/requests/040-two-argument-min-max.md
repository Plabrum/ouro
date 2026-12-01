# 040: `min(a, b)` / `max(a, b)` are not available

**Hit by:** `examples/payroll`. **Tier: A** (cosmetic; existing design:
`min` takes one list and returns `T | None`).

Wanted: `Cents(min(raw, 7500))`, `min(hours, 40)`.

Wrote instead: `raw if raw < 7500 else 7500` and
`hours if hours < 40 else 40`, 3 times in `rules.ouro` and `model.ouro`.
`min([a, b])` would return `int | None`, so it is no help. Payroll caps and
floors are everywhere; this will keep coming up.


## Judgment (JC-022)

Decided: build `min(a, b)` and `max(a, b)` for two same-typed `int`, `float` or `str` values, returning `T` (not optional), alongside the list form; arity overload follows `range`. Float NaN leaves `a`, as in Python. See `docs/judgment-calls.md` JC-022.
