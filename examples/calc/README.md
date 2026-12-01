# calc

Evaluates arithmetic expressions with variables and `let` bindings, and
prints each expression with its result or error: `(1 + (2 * 3))  = 7`,
`(1 / (3 - 3))  error: division by zero`, `(x + 1)  error: unknown variable
x`. It finishes with 100,000 nested `let` bindings (a counter that reaches
`9223372036854775807` exactly, then overflows one step later) and a
left-nested sum 10,000 deep.

## Run it

```
ouro run examples/calc/main.ouro
```

## What it uses

- **Recursive enums**: `Expr` (numbers, variables, unary minus, binary
  operations, `let`), `Env` (a linked list of bindings), `Op`, `EvalError`.
- **`match` exhaustiveness**: `symbol`, `apply` and `show` match every `Op`
  and `Expr` case with no wildcard; adding an operator would fail to compile
  until each is updated.
- **`raises` and `try`/`except`**: `eval(expr, env) -> int raises EvalError`.
  Each failing sub-evaluation propagates on its own, with no code at the
  call; `show_eval` turns the error into text with `try`/`except`.
- **`checked_*`** for overflow, with `None` mapped to `EvalError.Overflow`;
  division by zero is checked first so it is reported as its own error.
- **Tail calls**: `eval` of a `let` ends in `return eval(body, ...)`, and
  `lookup` and the tree builders (`increments`, `left_sum`) are self tail
  calls, so the 100,000-deep chain runs in a loop.
- f-strings, string `+`, `str(n)`.

## What was awkward

- **No parser** (request 017). A `str` can't be indexed, sliced or split, so
  trees are built in code and the program prints them instead of parsing
  them.
- **Turning `None` into an error** (request 018). Every `checked_*` call is
  three lines (`x = checked_op(a, b) except: raise EvalError.Overflow` then
  `return x`).
- **Qualified constructors** (request 019): `Expr.Bin(Op.Add, ...)` is noisy
  to build, so `num`, `var` and `bin` wrap them. Patterns read well.
- **`sum` as a variable name** is rejected as a built-in (request 020).
- Only `let` is a tail call. Nested `Bin` evaluation is ordinary recursion
  (the left-nested sum, 10,000 deep, works; a 100,000-deep one also ran when
  tried by hand). Division is floor division (`-7 / 2 = -4`), as `//`.
