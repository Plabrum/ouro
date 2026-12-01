# 002: Name resolution and type checking (`ouro check` complete)

Second half of v0 milestone 1 (`docs/v0.md` §1). Task 001 built the lexer,
resilient parser, diagnostics, CLI and fixture harness. Read
`docs/decisions.md` (Paradigm, Types, Numbers, Equality) and
`docs/architecture.md` (Modules and name resolution, Types, Checking strategy,
Narrowing, Analyses after type checking) first.

## Build (single file, v0 subset only)

1. **`sema/resolve.rs`**: every name use resolves to a function, parameter,
   local, or built-in. Built-ins for v0: `print`, `int`, `float`, `str`,
   `None`, `True`, `False`, plus the standard library functions
   `checked_add`, `checked_sub`, `checked_mul`, `checked_div` (all
   `(int, int) -> int | None`). Unknown names are errors ("unknown name
   `foo`", with a "did you mean `food`?" note when there is an obvious near
   match). **No shadowing**: binding a name that is already visible (local,
   parameter, top-level function, built-in) is an error that points at the new
   binding and has a secondary label at the earlier one. Sibling branches
   (`if`/`elif`/`else` arms) may each bind the same name. Names bound in a
   block do not escape it. Duplicate top-level function names are errors.
2. **`sema/types.rs` + `sema/check.rs`**: the `Type` representation from
   architecture.md (only the v0 subset is reachable, but keep the enum shape),
   the flattening `optional()` constructor, the subtyping relation
   (`T <: T | None`), and a bidirectional checker:
   - Arithmetic: `+ - * // % **` on `int`; `+ - * / **` on `float`; `/` is
     float-only, `//` is int-only (message suggests the other); `+` on `str`
     concatenates. No implicit int/float mixing: suggest `float(x)` / `int(x)`.
   - `int(x: float) -> int`, `float(x: int) -> float`, `str(x)` for int,
     float, bool. (`int("...")` parsing is not v0.)
   - Comparisons `< <= > >=` on `int`, `float`, `str` (both sides the same
     type). `==`/`!=` require `Eq`: `int`, `str`, `bool`, `None`, and `T | None`
     when `T` is Eq. `==` on `float` is an error that explains why (NaN) and
     suggests comparing with `<`/`>` or a tolerance.
   - `and`, `or`, `not` and every condition require `bool` (no truthiness).
   - `x is None` / `x is not None` only on optional types (on a non-optional
     it's an error: "`x` is `int`, so it can never be None"). Narrowing per
     architecture.md, including surviving an early return
     (`if x is None: return ...`), inside `if x is not None:`, and through
     `and` (`x is not None and x > 3`). Using a `T | None` where `T` is
     expected gives a message that suggests an `is None` check.
   - Conditional expressions: both arms must agree (with optional widening).
   - f-strings: embedded expressions must be `int`, `float`, `bool`, `str`, or
     an optional of those.
   - `print(...)` takes any number of printable args (same set as f-strings),
     returns `None`.
   - Calls: positional + keyword args by Python rules, with errors for
     missing/extra/duplicate/unknown keyword arguments.
   - If a file defines `main`, it must be `def main() -> None` with no
     parameters (error otherwise). A *missing* `main` is not a `check` error
     (v1 library modules have none); `run`/`build` will require it later.
3. **Analyses**:
   - **Return paths**: every path of a non-`None` function reaches `return`
     ("missing return" error pointing at the function header, with a note on
     the path that falls off the end if easy). `-> None` functions may fall off
     the end or use bare `return`; `return e` in a `-> None` function with a
     non-None `e` is an error. Code after a statement that always returns is
     an "unreachable code" error.
   - **Discards**: an expression statement whose type isn't `None` is an
     error that suggests `_ = f(...)`. Only calls may stand alone; `x + 1` as
     a statement is an error.
   - **Error nodes** from the parser have an unknown/error type and produce no
     further diagnostics (no cascades). Same for uses of an unknown name: one
     diagnostic at the name, nothing downstream.
4. Keep going after errors: one run reports every independent problem.
5. Leave room for later stages: the checker should produce a typed IR or a
   type table keyed by node (codegen in task 004 needs every expression's type,
   the narrowing facts, and the coercion points). Choose whichever is simplest,
   and say which in your Result.

## Fixtures

- All existing `pass/` fixtures still pass (if a 001 pass fixture turns out
  to be semantically invalid, fix the fixture and say so).
- Add `pass/` fixtures covering narrowing (early return, `is not None`
  branch, `and`), optional widening in returns/args, keyword args,
  conditional expressions, `checked_*` returning `int | None`.
- Add `fail/` fixtures, each with one mistake unless stated:
  `unknown_name`, `type_mismatch_arg`, `type_mismatch_return`,
  `missing_return`, `shadowed_local`, `shadowed_param`, `shadowed_builtin`,
  `float_eq`, `int_float_mix`, `int_slash`, `optional_used_as_int`,
  `is_none_on_non_optional`, `condition_not_bool`, `discarded_result`,
  `bare_expression_statement`, `unreachable_code`, `call_missing_arg`,
  `call_unknown_keyword`, `bad_main_signature`, `two_unrelated_errors` (two independent
  type errors in different functions: both reported),
  `syntax_error_then_type_error` (a syntax error in one function and a type
  error in another: both reported — the v0 pass condition).

## Done when

- The v0 milestone 1 pass conditions hold, each proved by a named fixture:
  syntax error, unknown name, type mismatch, missing return, shadowed name
  (each with the right file:line:col); two unrelated mistakes both reported;
  a syntax error in one function still lets the others be checked.
- Unit tests for the checker cover the trickier rules (narrowing, flattening,
  optional subtyping, sibling-branch bindings).
- The standard "Done means" in `control/IMPLEMENTER.md` holds.

## Notes from task 001 (read these)

- Treat `StmtKind::Error` as "may or may not return, binds nothing",
  `ExprKind::Error` as an unknown type, and a `Decl` with `header_error` as
  existing with an unknown signature (missing parameter types are
  `TypeExprKind::Error`). Report nothing more about any of them.
- Expression statements currently accept any expression at parse time; the
  "only calls can stand alone" rule and the discard rule are yours.
- **Smallest int literal.** `-9223372036854775808` can't be written today
  because the lexer rejects `9223372036854775808` before the minus applies.
  Make unary `-` applied directly to that literal produce `i64::MIN` (in the
  lexer/parser or checker, whichever is cleanest), and keep the plain
  literal `9223372036854775808` an error. Add a pass fixture.

## Result

**What changed**

- `sema/types.rs`: `Type` in the architecture.md shape (`Int`, `Float`,
  `Bool`, `Str`, `None`, `Optional`, `List`, `Tuple`, `Named`, `Param`)
  plus `Error` for "unknown, already reported". `optional()` flattens
  (`optional(T | None) = T | None`, `optional(None) = None`). One subtyping
  relation `is_subtype` (reflexive, `T <: T | None`, covariant
  list/optional/tuple, `Error` compatible both ways), `join` for places two
  values meet (conditional arms, `==` sides), `is_eq`, `is_printable`.
- `sema/resolve.rs`: every name use maps to `Func`/`Local`/`Builtin`.
  Built-ins: `print`, `int`, `float`, `str`, `bool` (visible so it can't be
  rebound; calling it explains there is no truthiness), `checked_add/sub/
  mul/div`. `None`/`True`/`False` are keywords. No shadowing (label at the
  earlier binding, or a note for built-ins), sibling branches are separate
  scopes, names don't escape blocks, duplicate functions and parameters.
  Unknown names get "did you mean" (case-insensitive match or small edit
  distance, only if there's a single best match). If the name was bound in
  a block that has ended, the note explains that instead.
- `sema/check.rs`: a bidirectional checker covering every rule in the task.
  It checks against an expected type for arguments, annotated bindings,
  returns, and conditional arms, and synthesizes types otherwise. Narrowing
  uses true/false facts per condition through `is`/`is not`, `and`, `or`,
  `not`, and parentheses, and applies in `if`/`elif`/`else` arms, after an
  `if` (a fact holds afterwards if it holds in every arm that can fall
  through, which covers early return and `elif` chains), on the right side
  of `and`/`or`, and in conditional expressions. Also: Python-style
  argument matching, the discard rule, and the `main` signature check.
- `sema/flow.rs`: return paths (`Falls`/`Exits`/`Unknown`), "missing
  `return`" at the header with a label where control falls off, and
  "unreachable code" (first unreachable statement per block, with a label
  on the statement that always returns).
- `lib.rs`: `check_file` runs parse, then `sema::analyze`, and merges the
  diagnostics by position.
- **Smallest int literal**: the lexer emits `IntMinMagnitude` for exactly
  `9223372036854775808`. The parser turns `-` directly followed by it into
  `Int(i64::MIN)`, but not when `**` follows, since `-a ** b` is
  `-(a ** b)`. Anywhere else it reports the same "too large" error as
  before. Fixture `pass/int_limits.ouro`.
- `diag.rs`: a secondary label on the same line as the snippet above it
  adds only an underline row instead of printing the source line again
  (needed for `a * b` style messages). No existing snapshot changed.
- Parser: in `if x = 3:`, the half before `=` becomes an error node, so the
  checker doesn't add "condition must be `bool`" after the syntax error.

**Checker output (for codegen):** side tables keyed by AST span, in
`sema::Typed`: `expr_types` (every expression; narrowed uses get the
narrowed type), `coercions` (expression span → the wider type it is used
at; in v0 always a wrap into `T | None`), `unwraps` (name uses proved
non-`None` by narrowing), `local_types` (by `LocalId`), `sigs` (by
`FuncId`), and the `Resolution` (uses, bindings, locals, functions). I
chose span keys because every v0 expression node has a distinct span (a
parent always covers more text than its children), so this needed no node
IDs in the AST. If a later desugaring makes spans collide, switch to node
IDs.

**How to see it**

    cargo run -p ouro -- check tests/fixtures/pass/   # silent, exit 0
    cargo run -p ouro -- check tests/fixtures/fail/   # every diagnostic
    cargo test                                        # 67 unit + 5 fixture tests

Fixtures: 6 new pass (`narrowing`, `optional_widening`, `keyword_args`,
`conditional_expressions`, `checked_arithmetic`, `int_limits`) and the 21
fail fixtures the task lists. Every new snapshot was reviewed by eye. All
4 pass fixtures from 001 were already semantically valid, and none of the
14 syntax snapshots from 001 changed. Pass conditions → fixtures:
syntax error (`syntax_*`), unknown name (`unknown_name` 6:12), type
mismatch (`type_mismatch_arg` 9:18, `type_mismatch_return` 5:12), missing
return (`missing_return` 4:1), shadowed name (`shadowed_local` 6:5,
`shadowed_param` 6:9, `shadowed_builtin` 5:5), two unrelated mistakes
(`two_unrelated_errors`), and a syntax error that doesn't stop checking
(`syntax_error_then_type_error`).

**Judgment calls**

- *Following the spec literally:* `int(x)` takes only `float`, `float(x)`
  only `int`, and `str(x)` only `int`/`float`/`bool`. `int(n)` on an int
  says "already an `int`", and `int("5")` says parsing isn't supported
  yet. `print` and f-strings reject a value whose type is exactly `None`
  (such as `print(print())`). Optionals are accepted. `%` on `float` is an
  error.
- `x == None` is allowed (`None` and `T | None` are `Eq`), and narrowing
  only happens through `is`/`is not`. `x is <something other than None>`
  is an error that suggests `==`.
- Narrowing only narrows to `T`. The true branch of `x is None` doesn't
  narrow `x` to the `None` type.
- After shadowing, later uses resolve to the new binding (the one the user
  most likely meant).
- Unknown signature (header with a syntax error): calls to it aren't
  checked against a guess, and nothing about its header is reported again.
  Its body is still checked with whatever parameter types did parse.
- **Anti-cascade rules** beyond `Error` types:
  - Flow analyses and "might be `None`" are skipped in any function whose
    span contains a syntax error, because parser recovery may have dropped
    the `is None` check or the `return`.
  - An expression statement of unknown type (e.g. `returnx`) counts as
    "may return".
  - `x is Noen` (unknown name on the right) is treated as a `None` test, so
    the narrowing survives.
  - An unknown or repeated keyword argument suppresses "missing argument"
    (it's usually the misspelled parameter).
  - A positional argument after a keyword one (a syntax error) skips
    argument matching.
- **Same check as 001:** I deleted each character of every pass fixture in
  turn (8,527 variants, no panics). 4,176 variants give exactly one
  diagnostic, 2,800 give none (comments, whitespace, ...), 412 give two,
  and 139 give three to seven. Most of the remainder is legitimate
  repetition. For example, deleting the `(` in `def classify(n: int)`
  renames the function to `classifyn`, and then every call site gets its
  own "unknown name `classify`" (rustc does the same).

## Notes for controller

- Repeated uses of one unknown name are each reported, one per use. If that
  turns out noisy in the editor, the resolver could report the first use
  and add "used N more times".
- Deleting `d` from `def` loses the whole function in the parser
  ("expected a declaration"), so its callers then get "unknown name". The
  parser could keep the header as a `Decl` with `header_error` when a line
  at column 0 looks like `<word> name(...) -> T:`. That's a parser change,
  so I left it.
- `diag.rs` now renders same-line secondary labels compactly (see Result).
  Task 003's LSP can map labels to `relatedInformation` unchanged.
