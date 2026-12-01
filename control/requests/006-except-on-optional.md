# 006: Early return on `None` is four lines per step

**Hit by:** `examples/interest` (task 008).
**Tier: A** (in the docs, not built): `decisions.md` Errors, Proposed:
"`except` also applies to `T | None`". v1 plans it; v0 doesn't have it.

## What I wanted to write

```python
def next_balance(balance: int, rate_bps: int, deposit: int) -> int | None:
    scaled = checked_mul(balance, rate_bps) except: return None
    rounded = checked_add(scaled, 60000) except: return None
    with_interest = checked_add(balance, rounded // 120000) except: return None
    return checked_add(with_interest, deposit)
```

## What I had to write

```python
def next_balance(balance: int, rate_bps: int, deposit: int) -> int | None:
    scaled = checked_mul(balance, rate_bps)
    if scaled is None:
        return None
    rounded = checked_add(scaled, 60000)
    if rounded is None:
        return None
    with_interest = checked_add(balance, rounded // 120000)
    if with_interest is None:
        return None
    return checked_add(with_interest, deposit)
```

Narrowing after the early return works well; it's just long. The ratio
(three lines of `None` plumbing per line of arithmetic) pushes people back to
plain `*` and `+`, which trap. That's the opposite of what `checked_*` is for.

## Suggestion

Build the Proposed `except` on `T | None` when `except` on `Result` lands in
v1. No new design needed. Also worth weighing in the `?` decision ("revisit
once an action with two or three fallible calls exists"): this function has
three.

## Controller triage

**A, accepted.** Built by task 011 (`except` on `Result` and `T | None`).
`examples/interest` should then use it. The `?` question stays deferred per
decisions.md; this example is recorded as evidence.
