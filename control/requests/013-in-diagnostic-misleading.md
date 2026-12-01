# 013: bug: `x in xs` in a conditional expression gives a misleading error

**Hit by:** `examples/life`. **Tier: bug** (diagnostic quality).

Repro (`ouro check`):

```python
def f(xs: list[int]) -> int:
    return 1 if 3 in xs else 0
```

Output (from my program, `[1 if (r, c) in alive else 0 for ...]`):

```
error: expected `else` in the conditional expression `a if condition else b`, found `in`
```

The `else` is there; the real problem is that `in` is not an operator. A
Python programmer will be confused by this message. Better: "`in` is not an
operator in Ouro" (with a hint toward the future `in` of request 010, or a
`len([... if ...]) > 0` workaround).

## Decided: JC-004

`in` / `not in` on lists (see `docs/judgment-calls.md` JC-004). Built by task 022.
