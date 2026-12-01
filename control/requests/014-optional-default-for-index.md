# 014: indexing nested lists needs a lot of ceremony

**Hit by:** `examples/life`. **Tier: B**.

Wanted, a dead cell off the edge:

```python
def cell(grid: list[list[int]], row: int, col: int) -> int:
    return (grid[row] or [])[col] or 0     # or grid.get(row)...get(col, 0)
```

Wrote:

```python
cells = grid[row]
if cells is None:
    return 0
value = cells[col]
if value is None:
    return 0
return value
```

`xs[i]` returning `T | None` is the right design, but "use this value or a
default" is the most common thing to do with it. A default operator or
`xs.get(i, default)` (name is a placeholder) would turn eight lines into one.
Docs have `except` for optionals, which is not the same as a default.

## Decided: JC-007

Nothing beyond `except` on `T | None` (JC-007, task 011b). `examples/life` switches once it lands.
