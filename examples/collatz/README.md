# collatz

For each `n` from 1 to 30, prints the Collatz stopping time: how many steps
of "halve if even, `3n + 1` if odd" it takes to reach 1. Then finds the
start below 1,000,000 with the longest chain: 837799, taking 524 steps.

The search computes about 130 million steps with no memoization (v0 has no
lists or maps) and runs in under 2 seconds.

## Run it

```
ouro run examples/collatz/main.ouro
```

## What it uses

- A conditional expression (`n // 2 if n % 2 == 0 else 3 * n + 1`).
- Self tail calls as loops, including a search that carries its best result
  so far as arguments (`longest_below`).
- Overflow-checked `int` arithmetic: the largest value reached below
  1,000,000 is about 5.7e10, well inside 64 bits, so nothing traps.
- f-strings with expressions inside (`{stopping_time(n)}`).

## What was awkward

- **Returning two values** (request 009). `longest_below` naturally returns
  `(start, steps)`, but v0 has no tuples, so it returns the start and `main`
  calls `stopping_time(best)` again. Cheap here, but it's recomputation to
  work around the type system.
- **No memoization.** A cache of known stopping times would make the search
  much faster, but needs a list or map. Not needed at this size.

Otherwise this one was pleasant: the program is the definition of the
problem, written down.
