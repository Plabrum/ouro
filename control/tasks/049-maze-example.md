# 049: `examples/maze` — shortest path on a grid

Write a new example app the way a real user would: start from the problem.
Read `control/IMPLEMENTER.md` and **`docs/guide.md`** (the user guide) —
use it as your reference; consult `docs/decisions.md` only where the guide
is silent (note each time). Skim `examples/life/` (grid code) for layout
and README style.

## The program

A maze given as a list of strings in the program (`#` wall, `.` open, `S`
start, `E` end), 3 mazes including one with no path and one at least 60×30.
For each: find the shortest path with breadth-first search, print the
path length (or "no path"), and print the maze with the path drawn as `*`.
Also print how many cells were explored. Validate the input (ragged rows,
missing/duplicate `S`/`E`) and report bad mazes as errors, not crashes.

Write it naturally: records for positions, `T | None` for lookups,
`Result` for validation, comprehensions, tail recursion for the BFS loop.
Lists are immutable — if BFS on the large maze is slow (measure with
`time`), that is a finding: report the numbers, try the natural
improvements a user would (e.g. a visited grid rebuilt per layer vs per
cell), and file a request with the measurements if it stays slow. Don't
add language features.

## Rules

- File `control/requests/0NN-<slug>.md` (next free number) for anything
  awkward or missing: code wanted, code written, line counts, `maze` hit it.
- Compute `expected.stdout` independently with a short `python3` script
  and confirm `ouro run` matches byte for byte; paste the script into your
  Result (don't commit it).
- Must pass the examples harness and the dogfood budget test (add a
  `dogfood_budget.json` entry per file; aim for 0 cascades).
- `README.md`: what it does, language parts exercised, what was awkward,
  and the run time of the large maze.
- Before `IMPLEMENTER DONE`: `git status` clean, every file in your Result
  committed.

Done when the examples and dogfood tests pass with `maze` included and the
standard "Done means" holds.

## Result
**Changed:** new `examples/maze/` (`main.ouro`, `expected.stdout`,
`README.md`), a `maze/main.ouro` entry in
`editors/nvim/test/dogfood_budget.json` (0 cascades, max 3 diagnostics), and
`control/requests/042-index-with-default-and-enumerate.md`.

**See it:** `ouro run examples/maze/main.ouro`; `cargo test` (examples and
the Neovim dogfood test) passes, clippy and fmt are clean.

**Performance:** the 61×31 maze (841 cells explored, path 122) takes 0.075 s
for the whole program (first run with compile: 1.5 s). Not slow, so no
performance finding and no layer-rebuild variants were tried. A distance grid
where each new cell rebuilds only its row is enough.

**Judgment calls:** the large maze has loops, so shortest paths tie; the
drawn path is chosen by walking back from `E` preferring up, down, left,
right (documented in the README, mirrored in the Python check). "Explored"
means cells reached when the search stops (the end's layer completes).
`docs/decisions.md` wasn't consulted; the guide was enough. Guide gap: `pass`
is accepted (`case _: pass`) but never mentioned in the guide.

**Independent check script** (`expected.stdout` is its output; identical to
`ouro run` with `cmp`):

```python
import re, sys
from collections import deque
src = open('examples/maze/main.ouro').read()
def lst(name):
    out=[]; on=False
    for l in src.split("\n"):
        if l.startswith(name+":"):
            if l.rstrip().endswith("]"): return re.findall(r'"([^"]*)"', l)
            on=True; continue
        if on:
            if l.startswith("]"): return out
            out+=re.findall(r'"([^"]*)"', l)
def solve(name, rows):
    print(f"== {name} ({len(rows[0])}x{len(rows)})")
    w = len(rows[0])
    for i, r in enumerate(rows):
        if len(r) != w:
            print(f"error: row {i+1} is {len(r)} wide, expected {w}"); return
    for r in rows:
        for ch in r:
            if ch not in "#.SE":
                print(f"error: unexpected character '{ch}'"); return
    S = [(i, j) for i, r in enumerate(rows) for j, c in enumerate(r) if c == 'S']
    E = [(i, j) for i, r in enumerate(rows) for j, c in enumerate(r) if c == 'E']
    for L, n in ((S, "start (S)"), (E, "end (E)")):
        if len(L) == 0: print(f"error: no {n} in the maze"); return
        if len(L) > 1: print(f"error: {len(L)} {n} cells (need exactly one)"); return
    s, e = S[0], E[0]
    dist = {s: 0}; q = deque([s]); par = {}
    # layered BFS: stop once the layer containing E is complete
    layer = [s]; d = 0
    while layer and e not in dist:
        d += 1; nxt = []
        for (r, c) in layer:
            for n in ((r-1,c),(r+1,c),(r,c-1),(r,c+1)):
                if rows[n[0]][n[1]] != '#' and n not in dist:
                    dist[n] = d; par[n] = (r, c); nxt.append(n)
        layer = nxt
    print(f"explored {len(dist)} cells")
    if e not in dist: print("no path"); return
    print(f"path length {dist[e]}")
    # walk back from E; among equally short ways, prefer up, down, left, right
    path = set(); p = e
    while dist[p] > 0:
        r, c = p
        p = next(n for n in ((r-1,c),(r+1,c),(r,c-1),(r,c+1)) if dist.get(n) == dist[p]-1)
        if p != s: path.add(p)
    print("\n".join("".join('*' if (i, j) in path else c for j, c in enumerate(r)) for i, r in enumerate(rows)))
for n, v in [("small","SMALL"),("blocked","BLOCKED"),("big","BIG"),("ragged","RAGGED"),("no end","NO_END"),("two starts","TWO_STARTS"),("bad character","BAD_CHAR")]:
    solve(n, lst(v))
```
