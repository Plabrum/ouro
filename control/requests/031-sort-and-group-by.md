# 031: no sorting and no keyed grouping

**Hit by:** `examples/report`. **Tier: B**.

The report totals units and revenue per region and per product, listed
alphabetically. There is no `sorted`, no `dict`, and no list `sort`, so each
total is kept in a `list[Total]` and `add_to` walks the list recursively to
either update the matching name or insert at the sorted position (about 12
lines, quadratic, and shared by both groupings only because both keys are
`str`).

Wanted, any one of:

```python
sorted(names)                        # list[str] (and list[int], list[float])
sorted(totals, key=lambda t: t.name) # needs first-class functions
```

or a map type for grouping. The smallest useful thing is `sorted` on
`list[int]`, `list[float]` and `list[str]` (the types `max`/`min` already
accept), which would let the report collect names, dedupe, and look totals
up instead of inserting in order.

## Decided: JC-014

Not added (JC-014); keep the ordered insert. `sorted[T: Ord]` agreed for an example that sorts scalars; keyed sort / `Map` decided together with function values.
