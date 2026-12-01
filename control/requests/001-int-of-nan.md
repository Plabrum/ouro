# 001: `int(x)` on NaN traps, but NaN isn't an accepted runtime failure

**Hit by:** red team (task 009), not an example yet.
**Tier: C** (changes what counts as an accepted runtime failure, or changes a
core conversion's type). Not built. Current behaviour stays: `int(nan)`
traps with `runtime error: can't convert `nan` to `int``, exit 101.

## Problem

`decisions.md` lists the accepted runtime failures: integer overflow, stack
exhaustion, out of memory, and integer division by zero. `int(inf)` and
`int(1e300)` trap as *overflow*, which fits. `int(nan)` has no such excuse:
it's a data-dependent failure, like division by zero, that the type system
doesn't mention.

## What I wanted to write

```python
n = int(ratio * 100.0)   # ratio came from data; may be nan
```

## Options

1. **Keep the trap, and add "converting NaN to `int`" to the accepted-failure
   list**, alongside division by zero, as a pragmatic exception. Cheapest;
   consistent with how `//` by zero is handled.
2. **`int(x: float) -> int | None`**, `None` for NaN and out-of-range. Fully
   honest, but every float→int conversion then needs an `is None` check or
   `except`, which is noisy for the common case.
3. **Two functions:** `int(x)` traps (as 1), plus `checked_int(x) -> int |
   None`, mirroring `checked_div` for code that handles bad data.

## Recommendation

Option 3: it mirrors the existing `//` / `checked_div` pair exactly, so it
adds no new idea. Until Phil decides, option 1's behaviour is what's built.

## Decided: JC-001

See `docs/judgment-calls.md` JC-001: keep the trap; NaN→int becomes an accepted "for now" failure like integer division by zero. `checked_int` waits for an example.
