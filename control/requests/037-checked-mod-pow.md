# 037: `checked_mod` and `checked_pow`

**Hit by:** `examples/parse` (split from request 036).

`%` and `^` in the parser's evaluator need guard code because only
`checked_add/sub/mul/div` exist: `power` and `power_loop` (17 lines) and the
`Mod` arm (5 lines) of `examples/parse/evaluator.ouro`.

Wanted: `checked_mod(a, b)` and `checked_pow(a, b)`, both `-> int | None`.

## Triage (controller)

**Tier A** (decisions.md: "The standard library adds `checked_*` functions
that return `int | None`"; these two are simply unbuilt), with the B-level
details recorded in "Decided overnight":

- `checked_mod(a: int, b: int) -> int | None`: `None` when `b == 0`;
  otherwise Python's floor-semantics `%` (sign of the divisor), which never
  overflows (`MIN % -1 == 0`).
- `checked_pow(base: int, exp: int) -> int | None`: `None` when `exp < 0` or
  the result overflows `int`; `checked_pow(x, 0) == 1` (including `0`).

Task 037.
