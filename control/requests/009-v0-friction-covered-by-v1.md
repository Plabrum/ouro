# 009: v0 friction that v1's planned features remove

**Hit by:** all three v0 examples (task 008).
**Tier: A** (all already planned for v1). Nothing to build now. This is
evidence for the v1 work, from writing real v0 programs.

## Returning two values (tuples)

`examples/collatz` searches for the start with the longest chain. The
natural result is the pair:

```python
def longest_below(n: int, limit: int, best: tuple[int, int]) -> tuple[int, int]:
    ...
best, steps = longest_below(1, 1000000, (1, 0))
```

v0 can return one `int`, so the search returns the start and `main`
recomputes its stopping time.

## "Never" versus "overflowed" (enums)

`examples/interest`'s `months_until` returns `int | None`, with `None` for
"not within 100 years". Its checked arithmetic can also fail, and the only
way to say so is the same `None`. The honest type is a three-case result
(`Reached(months) | Never | Overflow`), which needs enums. The example
documents the conflation in a comment.

## Unchanged arguments threaded through every recursive call (records)

Iteration is recursion, which reads fine. But every loop helper re-passes
everything the loop needs, unchanged:

```python
def months_from(balance: int, rate_bps: int, deposit: int, target: int, month: int) -> int | None:
    ...
    return months_from(next, rate_bps, deposit, target, month + 1)
```

`rate_bps` and `deposit` travel through `next_balance`, `balance_after`,
`months_from`, `months_until`, `print_years` and `report_goal`. A
`record Plan` (v1) would make it `months_from(plan, next, target, month + 1)`.

## One walker per question (lists)

`examples/primes` has `count_below`, `sum_below` and `nth_prime`, three copies
of "walk the primes", because there's no list to build once and then
`len`/`sum`/index. `range` plus comprehensions (v1) make this
`primes = [p for p in range(2, 100) if is_prime(p)]`.

## Controller triage

Evidence only; all planned for v1 (tasks 010-013). Examples get revisited once those land.
