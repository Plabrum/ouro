# parse

A calculator that reads its program from text. Ouro has no file I/O, so the
"file" is the list `LINES` in `main.ouro`. For each line it tokenizes,
parses, evaluates, and prints the line, then either the result or a one-line
error with its column:

```
> y - 7 / 2
  (y - (7 / 2)) = 17
> 3 + * 4
  error at col 5: expected a number, found '*'
```

The parenthesized form is the parsed tree written back, to show precedence:
`^` (right-associative) binds tighter than unary minus, then `* / %`, then
`+ -`, all left-associative. `-2 ^ 2` is `-4` and `2 ^ -1` is allowed
syntactically (it fails as "negative exponent"), as in Python.
`let name = expr` binds a variable for the lines after it.

Integers only, 64-bit. `/` is **floor division** and `%` takes the sign of
the divisor, both as in Python (`-7 / 2 = -4`, `-7 % 3 = 2`, `7 % -3 = -2`).

Errors: unexpected character, unexpected end, unbalanced parenthesis,
unknown variable, division by zero, overflow (also for a literal that is too
large, and for `^` results), negative exponent. A failed line changes
nothing; later lines still run.

## Run it

```
ouro run examples/parse/main.ouro
```

## Files

- `syntax.ouro`: tokens, the `Expr` tree, `Failure(col, message)`, `show`.
- `lexer.ouro`: `chars` plus a recursive scan; `parse_int` for literals.
- `parser.ouro`: recursive descent, one function per precedence level.
- `evaluator.ouro`: `evaluate` with `checked_*` and an `Env` linked list.
- `main.ouro`: the embedded program and the line-by-line driver.

## What it uses

- Multiple modules importing enums, records and functions.
- `chars`, `parse_int` and indexing (`cs[i]` is `str | None`, turned into
  `""` at the end of the line with `except:`).
- Recursive enums, exhaustive `match`, list patterns (`[s, *rest]`),
  `case _` where only one variant matters.
- `raises Failure` threading errors through every stage with no code at the
  calls, so nothing traps; `checked_add/sub/mul/div/mod/pow` for overflow and zero
  divisors.
- Tail calls for every loop (token scan, left-associative operator chains,
  the line driver).

## What was awkward

- **No loops**, as designed: the scanner, the operator chains
  (`sum_rest`, `term_rest`) and the driver are tail-recursive functions that
  carry their state.
- **No tuples needed, but no multiple returns either**: a parse step returns
  the expression and the remaining tokens, so there is a `Parsed` record
  (and `Run` in the lexer).
- **Asking "is the next token a `+`?"** used to need helpers that turned a
  token back into text (request 036). With `Token implements Eq` it is
  `token_of(ts) == Token.Symbol("+")`; only `name_of` remains, to pull out
  the variable name in `let`.
- Typing `case [` in the middle of a helper like `name_of` used to cascade into
  unrelated "unknown name" errors in the editor; splitting the list match
  from the token match (`token_of`) avoids it.
