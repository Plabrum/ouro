# 003: Top-level constants

**Hit by:** `examples/primes` (task 008).
**Tier: A** (already in the docs, not built). `decisions.md`, Contracts:
"Immutable top-level declarations are allowed." v0's subset (`v0.md`) only
lists `def`, so the parser rejects them today.

## What I wanted to write

```python
COLUMN_WIDTH = 4
PER_ROW = 10


def row_from(p: int, left: int, limit: int) -> str:
    ...
    return right_align(p, COLUMN_WIDTH) + row_from(next_prime(p), left - 1, limit)
```

## What I had to write

```python
# Wanted a top-level constant (`COLUMN_WIDTH = 4`); v0 only allows `def`.
def column_width() -> int:
    return 4
```

and `column_width()` at every use. Today's error is clear
(`expected a declaration (`def`) at the top level`), but the note
("statements belong inside a function") points away from the feature the
docs promise.

## Suggestion

Allow `NAME = <expr>` and `NAME: T = <expr>` at the top level. Simplest
first cut: the initializer must be a literal or an expression over literals
and other constants (no calls), so there's no evaluation-order question.

## Controller triage

**A, accepted.** Built by task 013 (top-level values, lazily initialized,
self-reference rejected). Then `examples/primes` should switch to constants.
