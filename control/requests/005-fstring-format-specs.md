# 005: Format specs in f-strings

**Hit by:** `examples/primes`, `examples/interest` (task 008).
**Tier: B** if it's a fixed subset of Python's mini-language; **C** if it
should be extensible per type. The task file notes v0 deliberately has none.

## What I wanted to write

```python
print("".join(f"{p:>4}" for p in row))          # right-align in 4 columns
print(f"{year:>4}{money(d):>14}{money(i):>14}")  # table columns
two = f"{pennies:02}"                             # zero-pad cents
dollars = f"{cents // 100:,}"                     # thousands separators
```

## What I had to write

`spaces`, `width_of`, `right_align`, `three_digits`, `with_commas`,
`commas_width`, `money_width`, `money_column`, `int_column` and
`text_column`: about 60 of the 200 lines of `examples/interest/main.ouro`,
and about 20 lines of `examples/primes/main.ouro`, are hand-rolled formatting.

## Suggestion

Python's syntax, a fixed subset, checked at compile time against the value's
type: fill and align (`<`, `>`, `^`), width, zero-pad (`0`), `,` for
grouping on `int`, and `.N` / `.Nf` precision on `float`. An unknown spec is a
compile error at the f-string, not a runtime one. That covers every case
above without user-defined formatting.

## Controller triage: **C** (waiting for Phil)

A format-spec mini-language is new syntax inside f-strings, and reasonable
people would choose differently (Python's subset vs. helper functions vs.
per-type extensibility). Not built. Measured cost today: about 30% of
`examples/interest/main.ouro` is hand-rolled padding and grouping.

### Options

1. **Python's syntax, fixed subset, checked at compile time** (fill/align
   `< > ^`, width, `0`, `,` on int, `.N`/`.Nf` on float). An unknown or
   type-mismatched spec is a compile error at the f-string. Familiar to the
   Python programmers Ouro targets; no runtime failures; no extensibility.
2. **No specs; stdlib helpers** (`pad_left(s, n)`, `pad_right`,
   `group_thousands(n)`, `fixed(x, places)`) plus `len(str)`. No new syntax;
   more verbose at call sites; helpers compose with any string.
3. **Specs dispatched to a per-type `Format` contract** so records/newtypes
   can format themselves. Most flexible; most design (and it interacts with
   contracts and the open "codecs" story).

### Recommendation

Option 1. It's what a Python programmer reaches for first, it's checked
entirely at compile time (fits the core thesis), and it removes the largest
source of boilerplate the examples have found. Leave option 3 for later; a
fixed subset doesn't block it.

## Decided: JC-002

See `docs/judgment-calls.md` JC-002: strict Python subset `[<|>][0][width][,]`, checked at compile time. Built by task 017.
