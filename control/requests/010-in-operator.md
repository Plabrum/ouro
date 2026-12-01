# 010: membership test with `in`

**Hit by:** `examples/life`. **Tier: B** (small, one obvious answer).

Wanted:

```python
[1 if (r, c) in alive else 0 for c in range(w)]
```

`in` does not exist, so I wrote a helper:

```python
def is_alive(alive: list[tuple[int, int]], r: int, c: int) -> bool:
    return len([1 for pos in alive if pos == (r, c)]) > 0
```

Python programmers reach for `x in xs` constantly. It needs `Eq` on the
element type, which the docs already define. Also useful: `any`/`all`.

See also request 013 (the diagnostic when `in` is used).

## Decided: JC-004

`in` / `not in` on lists (see `docs/judgment-calls.md` JC-004). Built by task 022.
