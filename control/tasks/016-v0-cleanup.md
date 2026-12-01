# 016: v0 cleanup from the red team (request 002)

Small, already-decided fixes. Read `control/requests/002-red-team-v0-small.md`
and the "Decided overnight" section of `docs/decisions.md`. Each item gets a
fixture that fails before the fix.

1. **Tail position through conditional expressions.** In
   `return f(a) if c else g(b)` where `f` (or `g`) is the enclosing function,
   that arm is a tail call and must compile to the loop, exactly like
   `return f(a)`. Nested conditionals too. Move
   `tests/fixtures/known/rt_005_*` into `pass/` (with `.stdout`) and make it
   recurse deep enough (≥ 1,000,000) that it would overflow without the fix.
2. **Number literals like Python.** `007` (leading zero on a non-zero
   decimal), `1__0`, `1_` and `_1`-style mistakes are lexer errors with
   Python-like wording ("leading zeros in decimal integer literals are not
   permitted; use an 0o prefix for octal integers"). `0`, `00`, `0_0`,
   `0.5`, `007.5` (float) stay valid as in Python. Fail fixtures.
3. **`str()` accepts what f-strings accept** (including optionals:
   `str(None)` → `"None"`, `str(x)` for `int | None`). Pass fixture.
4. **f-string nested quotes message.** `f"{"a"}"` gets: "a string inside an
   f-string `{}` can't use the same quote as the f-string; use `'a'`"
   pointing at the inner quote. Fail fixture.
5. **Build-dir collisions.** The generated project directory and package
   name derive from a hash of the canonical source path (keep a readable
   stem prefix), so `Foo.ouro`/`foo.ouro` and `a-b.ouro`/`a_b.ouro` in one
   directory never share a build dir. Test it.
6. **Long diagnostic lines.** When the source line shown in a diagnostic is
   longer than ~120 characters, show a window around the caret with `...`
   on the cut side(s). Snapshot test.

Then record items 1–3 in your Result as "for the controller to add to
Decided overnight" (don't edit `docs/`).

## Done when

All six items done with fixtures/tests; the standard "Done means" holds.

## Added after task 008 (requests 004, 007, 008)

7. **`len(s: str) -> int`**, counting Unicode code points (request 004;
   tier B). Pass fixture. `str * int` is **not** part of this.
8. **f-string error cascade** (request 007): `x = f"{"a"}"` must keep the
   binding `x` like other broken initializers do, so `print(x)` afterwards
   reports nothing. Fail fixture with exactly one diagnostic.
9. **CLI `--help`** (request 008): `ouro <command> --help`/`-h` print usage
   (exit 0); any other argument starting with `-` that a command doesn't
   know is "unknown option `--x`" (exit 2), not a missing file. Tests.

## Result

All nine items are done, each with a fixture or test that fails without the fix.
`cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`
are clean, and the examples still pass.

1. **Tail calls through conditional expressions** (`codegen/rust.rs`). A `return`
   whose value is a conditional expression (inside parentheses or not, nested to
   any depth) with a self call in an arm becomes an `if` with a `return` or a jump
   back to the loop in each branch. `rt_005` moved to
   `tests/fixtures/pass/tail_call_in_conditional_expression.ouro`. It now also
   covers nested conditionals with tail calls in both arms, and an arm that needs
   a coercion (`int` into `int | None`) next to a tail call. It recurses 3 to 10
   million calls deep with a `str` argument. I checked that it ends in
   `runtime error: stack overflow` with the old codegen.
2. **Number literals** (`syntax/lexer.rs`, `literal_mistake`).
   - `007`, `01` and `0_7` get Python's exact message: "leading zeros in decimal
     integer literals are not permitted; use an 0o prefix for octal integers".
   - A misplaced `_` (`1__0`, `1_`, `1_.5`, `1_e5`, `0x1_`, `0x__1`) gets Python's
     "invalid decimal/hexadecimal/octal/binary literal", plus a note: "a `_` in a
     number goes between two digits, as in `1_000`".
   - These stay valid, as in Python: `0`, `00`, `0_0`, `007.5`, `0x_1F`, `1e1_0`.
   - Fixtures: `fail/syntax_number_literals`, `pass/number_literals`, and lexer
     unit tests.
3. **`str()`** now accepts exactly `Type::is_printable()`, the same check f-strings
   and `print` use: `int`, `float`, `bool`, `str` and optionals of those.
   `str(x)` for `x: int | None` holding `None` gives `"None"`. The error note
   now names the same list. Fixture: `pass/str_like_fstrings`.
4. **f-string nested quotes** (`lexer.rs`, `nested_same_quote`). `f"{"a"}"` now
   reports one error at the inner quote: "a string inside an f-string `{}` can't
   use the same quote as the f-string; use `'a'`". The suggestion swaps the
   quotes and escapes any of the other quote inside the string. `f"{x"` is still
   "never closed". Fixture: `fail/fstring_nested_same_quote`, plus lexer tests.
5. **Build dirs** (`codegen/project.rs`). The project is
   `.ouro/build/<stem>_<hash>` and the package is `ouro_<stem>_<hash>`, where the
   hash is FNV-1a of the canonical path (absolute if the file doesn't exist).
   Unit test `similar_names_in_one_directory_never_share_a_build` covers
   `Foo`/`foo` and `a-b`/`a_b`, and checks that `sub/../Foo.ouro` maps to the
   same build as `Foo.ouro`.
6. **Long diagnostic lines** (`diag.rs`). A shown line longer than 120 columns is
   cut to a 120-column window that keeps 40 columns left of the caret, with `...`
   on each cut side. Labels on the same line share that window and are clipped to
   it. Snapshot: `fail/long_source_lines`, plus unit tests for the window math and
   shared labels.
7. **`len(s: str) -> int`** counts code points (`ouro_rt::str_len`). It is
   positional-only, as in Python (`len(s="x")` is an error). It is also added to
   the tree-sitter highlight query. Fixtures: `pass/str_len`,
   `fail/len_wrong_argument`, plus a runtime unit test.
8. **f-string cascade**. Part of the fix for item 4: the bad f-string is now a
   single error token, so `x` stays bound and `print(x)` reports nothing. The
   fixture shows exactly one diagnostic.
9. **CLI** (`main.rs`, test `tests/cli.rs`).
   - `ouro <command> --help`/`-h`, anywhere in the arguments, prints the usage
     and exits 0.
   - An unknown argument starting with `-` gets "error: unknown option `--x`"
     plus the usage, and exits 2.
   - `fmt --check` and `build -o` still work, and `-o`'s value is never read as
     an option.

How to see them: `cargo test`. Or try `ouro check tests/fixtures/fail/long_source_lines.ouro`,
`ouro run tests/fixtures/pass/tail_call_in_conditional_expression.ouro` and
`ouro fmt --help`.

**For the controller to add to Decided overnight:** items 1–3 are already listed
there in the words the task gives. These details could be added:

- Tail position goes through nested conditional expressions and parentheses.
- Number literals use Python's exact messages: "leading zeros in decimal integer
  literals are not permitted; use an 0o prefix for octal integers" and "invalid
  decimal literal".
- `str(x)` accepts `str` itself (`str("s")` used to be an error saying it was
  "already a `str`").

### Judgment calls

- **`str(None)` with the literal `None`** is still rejected ("`str(...)` can't
  convert a `None`"). Bare `None`-typed values are rejected by `print` and
  f-strings too (`Type::None` is not printable). I read "accepts exactly what
  f-strings accept" as the rule, and "`str(None)` → `"None"`" as the value of an
  optional that holds `None`, which works. If Phil wants the literal to work,
  make `Type::None` printable, and `print` and f-strings follow.
- **`str("s")`** is now accepted. It used to be an "already a `str`" error, and
  "exactly what f-strings accept" includes `str`.
- **"`_1`-style mistakes"**: `_1` is a name in Python and in Ouro, so I took the
  item to mean an `_` that isn't between two digits inside a literal. `1._5`
  lexes as `1` `.` `_5` (Ouro has no `1.` float), so it gets the existing
  "fields and methods aren't supported yet" error rather than a literal error.
- **Nested-quote detection** is a heuristic: the f-string's own quote inside `{}`
  counts as a nested string when another such quote follows on the line, with a
  `}` after it. Otherwise the error is still "never closed".
- **`--help` after a command** prints the general usage, not a separate usage
  for that command.

## Notes for controller

- `tests/fixtures/known/` is now empty, so git no longer tracks it.
