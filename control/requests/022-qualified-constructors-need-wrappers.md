# 022: qualified constructors make tree-building noisy

**Hit by:** `examples/calc`. **Tier: A** (the rule is in `decisions.md`,
"Enums": constructors are always qualified in expressions).

Wanted, to build `1 + 2 * 3`:

```python
Bin(Add, Num(1), Bin(Mul, Num(2), Num(3)))
```

Wrote instead, in the test cases, the fully qualified form
`Expr.Bin(Op.Add, Expr.Num(1), Expr.Bin(Op.Mul, ...))`, and then three
one-line wrapper functions (`num`, `var`, `bin`) to keep the cases
readable. Patterns are unqualified, so the same tree reads nicely in `match`
and badly when built. No change asked for; this is data for revisiting the
rule (e.g. allowing the bare name when the expected type is known, as
patterns do, so `bin(Add, ...)` needs no `Op.`).

## Controller triage

Evidence only. "Constructors are always qualified in expressions" is a Decided rule in `decisions.md`; not changed overnight. Recorded for Phil in the build log.
