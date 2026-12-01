# primes

Prints the primes below 100 in rows of ten, right-aligned in four-character
columns, then their count (25) and sum (1060), and the 10,000th prime
(104729).

## Run it

```
ouro run examples/primes/main.ouro
```

## What it uses

- Recursion for every loop: trial division (`has_divisor_from`), walking
  from one prime to the next (`next_prime`), table rows, count, sum, and the
  n-th prime. Each is a self tail call, so it compiles to a loop; finding the
  10,000th prime takes about 100,000 calls with no stack growth.
- `and`/`not` with short-circuiting (`n >= 2 and not has_divisor_from(n, 2)`).
- Floor `//` and `%`, comparisons, f-strings with a format spec
  (`f"{p:>4}"`), string `+`.

## What was awkward

- **Right-aligning a number** (requests 004 and 005) took `spaces`,
  `width_of` and `right_align`, about 15 lines. With format specs (JC-002)
  it is `f"{p:>4}"`, as in Python. The column width is now written in the
  spec, so the `column_width()` function that stood in for a top-level
  constant (request 003) is gone too.
- **Three walks over the same primes** (request 009). `count_below`,
  `sum_below` and `nth_prime` each re-walk the primes, because v0 has no
  list to build once. Lists and `range` (v1) fix this.
- **Rows of ten** need two functions: `row_from` builds a row's text, and
  `skip_row` finds where the next row starts. With lists this is a slice;
  in v0 the row's end can't be returned alongside its text (no tuples).

Iteration as recursion was not itself awkward: each helper is short and
reads as "the answer for `n` in terms of `n + 1`".
