# 042: indexing with a default, and no way to index while iterating

**Hit by:** `examples/maze`. **Tier: A** (cosmetic; the program works).

Wanted: for a grid, `grid[r][c]` as "the value, or a default". Also a
comprehension that carries the index, to rebuild one cell of a grid
(`[d if c == col else x for c, x in enumerate(row)]`).

Wrote instead (all in `examples/maze/main.ouro`):

- A generic helper, used 6 times (4 lines):

  ```
  def at[T](xs: list[T], i: int, default: T) -> T:
      x = xs[i] except:
          return default
      return x
  ```

  plus two more hand-written bounds helpers of the same shape (`line`,
  `cell`), 5 lines each. Every nested lookup, `grid[p.row][p.col]`, needs
  two `T | None` steps, so `dist_at` is `at(at(dist, p.row, []), p.col, -1)`.
- To change one cell of a grid there is no `enumerate`, so
  `set_dist` loops over `range(len(row))` and re-reads each old value with
  `at(row, c, -1)`: 2 lines per level, 4 in all.

`maze` hit it in `line`, `cell`, `at`, `dist_at`, `set_dist` and `drawing`
(a `for row in [at(maze.cells, r, [])]` trick to bind a name inside a
comprehension). Possible shapes: a built-in `get(xs, i, default)`, and/or
`enumerate(xs)` giving `list[tuple[int, T]]` (a comprehension can't unpack a
tuple, so it would also want tuple binding in `for`).

## Triage (controller)

Covered by existing calls; nothing built.
- Indexing with a default: **JC-007** (nothing beyond `except` on optionals)
  stands. This is its second hit (`maze`'s 4-line generic `at` helper); the
  hit is recorded here as evidence for Phil.
- `enumerate`: needs tuple binding in a comprehension's `for`, which is
  request 041 (evidence for Phil). Same family.
