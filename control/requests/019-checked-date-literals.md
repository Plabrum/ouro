# 019: building a known date needs an `is None` check

**Hit by:** `examples/ledger/main.ouro`. **Tier: B.**

Wanted: a date I wrote down by hand, as a plain `Date`:

```python
feb_14 = Date.of(2026, 2, 14)
mar_01 = Date.of(2026, 3, 1)
```

Got: `Date | None` for each, because `Date.of` is checked. A scenario with
five dates needs

```python
if feb_10 is None or feb_14 is None or ...:
    print("bad date")
    return
```

Wrote exactly that. The check can never fail for a literal. An obvious
answer: a compile-time-checked date literal (or `Date.of` of three int
literals folding to `Date`), tier C if it means new literal syntax.

## Decided: JC-009

Not added (JC-009): `feb_14 = Date.of(2026, 2, 14) except: return`, one per date. Task 022 updates the ledger. Compile-time folding of literal `Date.of` agreed if the pattern recurs.
