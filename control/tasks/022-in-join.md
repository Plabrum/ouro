# 022: `in` / `not in` and `join` (JC-004, JC-005)

Build exactly what `docs/judgment-calls.md` **JC-004** and **JC-005** specify;
read both in full. Requests: `control/requests/010`, `011`, `013`.

## Build (every layer)

1. `in` / `not in`: lexer/parser (comparison level, non-chaining, operand
   precedence as JC-004 says; comprehension `for x in` interplay),
   checker (`list[T]` on the right, `T` on the left, `T: Eq`; each error from
   JC-004), codegen, formatter, tree-sitter grammar + highlight, LSP hover
   unaffected. Request 013's misleading message must be gone; any remaining
   misuse of `in` names `in`.
2. `join(parts: list[str], sep: str) -> str`: built-in, iterative,
   one allocation; reserved name (no-shadowing applies). tree-sitter
   highlights it as a built-in.
3. Update `examples/life` to use `in` where natural, `join` for rendering
   (JC-005's example), and top-level constants (013a landed; request 015).
   Keep `expected.stdout` identical.

## Fixtures

`pass/membership`, `pass/join`; `fail/in_non_eq_element`,
`fail/in_not_a_list`, `fail/in_type_mismatch`, `fail/join_wrong_args`,
`fail/join_shadowed`.

## Done when

All above with fixtures; examples unchanged in output; standard "Done means".

## Added: parenthesized imports (request 017, tier B)

`from m import (a, b, c,)` with newlines inside the parentheses and an
optional trailing comma, exactly like Python. The formatter breaks a
`from ... import` that exceeds the line width into the parenthesized form,
one name per line with a trailing comma (and joins it back when it fits).
tree-sitter grammar too. Then update `examples/ledger/main.ouro`'s long
import line to use it (keep `expected.stdout` identical). Fixtures:
`pass/parenthesized_imports/` (multi-file), formatter case.

## Added: JC-008 / JC-009 follow-ups

- JC-008: when two string literals are adjacent (e.g. in an argument list),
  the parse error gets a note: "Ouro doesn't join adjacent strings; use `+`
  to concatenate them". Fail fixture `fail/adjacent_strings`.
- JC-009: in `examples/ledger/main.ouro`, replace the combined
  `if feb_10 is None or ...` check with one `x = Date.of(...) except:` per
  date (block form printing "bad date" if that reads better), output
  identical.

## Result

Built every layer for all four parts of the task.

- **`in` / `not in` (JC-004).** `BinOp::In`/`NotIn` at the comparison level
  (parser, non-chaining via the existing "comparisons can't be chained" path;
  `not in` is `not` followed by `in`). Checker: list on the right, left must
  match the element type, element must be `Eq`; messages as in JC-004
  (`` `in` needs a list on the right, found `str` `` with the substring note,
  `` `in` needs an `Eq` element type, but `list[float]` isn't `Eq` `` with the
  usual Eq notes, "can't test `str` against `list[int]`" for a mismatch).
  Optional lists get the usual might-be-None error. Codegen calls
  `ouro_rt::member` (O(n), `==`, never fails). Formatter prints it through
  the existing binary-operator path. tree-sitter: `in` and `not in` in
  `comparison_operator`, highlighted as `@keyword.operator` (the
  comprehension's `for`/`in` stay `@keyword.repeat`). Request 013's
  misleading message is gone; a stray `in` now says
  "expected an expression, found `in`".
- **`join` (JC-005).** `Builtin::Join`, reserved name; `ouro_rt::join` sizes
  the output first and allocates once, iterative. `join([1, 2], ",")` says
  `` `join` needs a `list[str]`, found `list[int]` `` with the
  `[str(x) for x in xs]` note. Highlighted as a built-in in tree-sitter.
- **`examples/life`** uses `WIDTH`/`HEIGHT`/`GENERATIONS` constants, `in` in
  `is_alive`, and `join` for `grid_text`; `expected.stdout` is unchanged.
- **Parenthesized imports (017).** Parser accepts `from m import (a, b,)`;
  the formatter joins an import that fits and otherwise prints the
  parenthesized one-name-per-line form with a trailing comma (comments kept).
  tree-sitter grammar, indent and fold queries updated.
  `examples/ledger/main.ouro` imports use it (and `orders` and the
  `catalog_isolation` fixture were reformatted by the formatter, since their
  long import lines now break).
- **JC-008.** A string directly after a string in any `expected ...` parse
  error gets the note "Ouro doesn't join adjacent strings; use `+` to
  concatenate them".
- **JC-009.** `ledger/main.ouro` uses one `Date.of(...) except:` block per
  date; output identical.

Fixtures: `pass/membership`, `pass/join`, `pass/parenthesized_imports/`,
`fail/in_non_eq_element`, `fail/in_not_a_list`, `fail/in_type_mismatch`,
`fail/join_wrong_args`, `fail/join_shadowed`, `fail/adjacent_strings`,
`tests/fmt/imports_and_in`, plus two tree-sitter corpus cases.

To see it: `cargo test`; `ouro run tests/fixtures/pass/membership.ouro`.

Judgment calls: `life`'s `show` prints `grid_text(grid) + "\n"` to keep the
old trailing blank line (the recursive version ended each row with `\n`, and
`join` doesn't). The pre-synthesis of `join`'s first argument skips an empty
`[]` literal so `join([], ", ")` still type-checks.

## Notes for controller

- Request 015/017/013 triage entries are now resolved by this task.
- `ledger/main.ouro` still has its own `join_with`; it could use the built-in
  `join` (left alone, not in scope).
