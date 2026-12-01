# 001: Workspace, lexer, resilient parser, `ouro check` (syntax only)

First of two tasks for v0 milestone 1 (`docs/v0.md` §1). This one builds the
syntax front end; task 002 adds name resolution and type checking on top.
Read `docs/v0.md`, `docs/decisions.md`, and `docs/architecture.md`
(Repository layout, Pipeline, Spans and diagnostics, Lexer, Parser, CLI,
Testing strategy) first.

## Build

1. **Cargo workspace** exactly as in architecture.md's layout: root
   `Cargo.toml` workspace with `compiler/` (crate `ouro`, binary + lib) and
   `runtime/` (crate `ouro_rt`, an empty lib for now). Add a `.gitignore` for
   `target/`.
2. **`span.rs` / `diag.rs`**: `FileId`, `Span` (byte offsets), a `SourceMap`,
   and `Diagnostic` (severity error/warning, message, primary span, optional
   secondary labels, notes). Rendering in rustc/Elm style:

   ```
   error: expected `:` after the function header
     --> tests/fixtures/fail/syntax_missing_colon.ouro:3:22
      |
    3 | def add(a: int, b: int) -> int
      |                                ^
   ```

   Line/column are 1-based and computed only at render time. Columns count
   characters, not bytes.
3. **Lexer** (`syntax/lexer.rs`) per architecture.md: INDENT/DEDENT from an
   indent stack, newline suppression inside brackets, `"`/`'` strings with
   Python escapes, f-strings lexed into literal pieces + embedded expression
   source with spans, int/float literals (64-bit overflow is a lexer error),
   keywords, comments kept in a side table (not in the token stream), tabs in
   indentation are an error, reserved Python keywords (`while`, `for` outside
   comprehensions, `class`, `lambda`, `global`, `nonlocal`, `try`, `raise`,
   `del`, `yield`, `with`, ...) and augmented assignments (`+=`, `-=`, ...)
   produce guiding errors from the parser (e.g. "`while` loops don't exist in
   Ouro; use recursion (a self call in `return` position compiles to a loop)",
   "bindings are immutable; write a new name instead of `x += 1`").
   Note `for` and `in` are legal inside comprehensions (v1), so lex them as
   keywords and let the parser reject a `for` *statement*.
4. **AST** (`syntax/ast.rs`): every node has a Span. Represent declarations as
   the generic `Decl { head, name, type_params, params, ret, relation, body }`
   described under "Declarations share one header shape", even though v0
   only uses `def`. Include an `Error` node for expressions and statements.
5. **Parser** (`syntax/parser.rs`): hand-written, resilient recursive descent
   with precedence climbing, following the precedence table in
   architecture.md. v0 surface (see v0.md "Language in v0"):
   - `def name(p: T, ...) -> T:` + indented block; type syntax: `int`,
     `float`, `bool`, `str`, `None`, `T | None` (parse general type
     expressions `Name`, `Name[T, ...]`, `A | B` so v1 can reuse it).
   - statements: `x = e`, `x: T = e`, `_ = e`, `return [e]`,
     `if/elif/else`, `pass`, expression statements.
   - expressions: literals (`True`, `False`, `None`, ints, floats, strings,
     f-strings), names, calls with positional and keyword args, field access
     `a.b`, indexing `a[i]`, parens, unary `-` and `not`, `+ - * / // % **`,
     `== != < <= > >=`, `is`, `is not`, `and`, `or`, `a if c else b`.
     Comparisons are not chained: `a < b < c` is a syntax error with a
     helpful message.
   - Recovery exactly as in architecture.md: a failed statement records an
     error and skips to the next line at the same or lower indentation; a
     broken declaration header skips to the next top-level declaration.
     One typo must not cascade into several diagnostics.
   - Parse the embedded f-string expressions with a sub-lexer starting at the
     right offset so their spans are correct.
6. **CLI** (`main.rs`): `ouro check <file|dir>`: parse each `.ouro` file
   (for a dir, recurse, sorted), print every diagnostic to stderr, exit 1 if
   any error, 0 otherwise (warnings don't fail). Passing files print nothing.
   Stub the other subcommands (`fmt`, `lsp`, `run`, `build`, `emit`) with a
   "not implemented yet" message and exit code 2. Use a tiny hand-written arg
   parser or `clap`, your choice.
7. **Fixture harness** (`compiler/tests/fixtures.rs` or similar): runs the
   real `ouro` binary on every `tests/fixtures/pass/*.ouro` (must exit 0 with
   empty output) and every `tests/fixtures/fail/*.ouro` (stderr must equal the
   `.stderr` snapshot). Paths in output are relative to the repo root; run the
   binary with cwd = repo root. `UPDATE_SNAPSHOTS=1 cargo test` rewrites
   snapshots. Make the harness easy to extend later with `.stdout` checks
   for `ouro run`.

## Fixtures to add

- `pass/`: at least 4 syntactically rich v0 programs (functions, if/elif/else,
  optionals in types, f-strings, every operator, conditional expressions,
  comments everywhere). They must also be **semantically valid** v0 programs
  (task 002 will type-check them), so keep them honest: no shadowing, every
  path returns, `def main() -> None` present.
- `fail/`: at minimum `syntax_missing_colon`, `syntax_bad_indent`,
  `syntax_unclosed_paren`, `syntax_chained_comparison`, `syntax_while`,
  `syntax_augmented_assign`, `syntax_tab_indent`, `syntax_int_too_large`, and
  `syntax_recovery_two_functions` (a syntax error in one function plus a
  second, independent syntax error in another function: both are reported,
  and nothing else).

## Done when

- `cargo run -p ouro -- check tests/fixtures/pass/` exits 0 silently.
- Every fail fixture's snapshot shows the right line:column and a clear
  message, with exactly one diagnostic per mistake (no cascades).
- Lexer and parser have unit tests (token streams incl. INDENT/DEDENT and
  f-strings; a few AST shape tests; recovery tests).
- The standard "Done means" in `control/IMPLEMENTER.md` holds.

## Result

**What changed**

- Cargo workspace: `compiler/` (crate `ouro`, lib + bin) and `runtime/`
  (crate `ouro_rt`, empty lib). `.gitignore` for `target/`.
- `span.rs`: `FileId`, `Span` (byte offsets), `SourceMap`/`SourceFile`
  (line starts; 1-based line/column computed on demand, columns in chars).
- `diag.rs`: `Diagnostic` (severity, message, primary span, optional primary
  label, secondary labels, notes) and rustc/Elm-style rendering. Tabs in a
  shown source line are expanded to 4 columns so carets line up.
- `syntax/lexer.rs`: INDENT/DEDENT from an indent stack; newline
  suppression in brackets; `"`/`'` strings with Python escapes
  (`\n \t \r \0 \a \b \f \v \\ \' \" \xHH \uHHHH \UHHHHHHHH`); f-strings
  as literal pieces + embedded expression spans (`{{`/`}}` escapes); ints
  (decimal, `0x`/`0o`/`0b`, `_` separators; >64 bits is an error) and floats;
  keywords; reserved Python keywords as `Reserved(word)`; `AugAssign(op)`;
  comments in a side table; tabs in indentation are an error.
- `syntax/ast.rs`: every node has a span; generic `Decl { head, name,
  type_params, params, ret, relation, body }`; `Error` nodes for expressions
  and statements; general type expressions (`Name`, `Name[T, ...]`,
  `A | B`, `None`).
- `syntax/parser.rs`: resilient recursive descent + precedence climbing per
  the architecture table; guiding errors for reserved keywords, `+=`,
  chained comparisons, `=` in an `if` condition, top-level statements,
  missing annotations / return types, etc. f-string expressions are parsed
  with a sub-lexer at their real file offset.
- `main.rs`: `ouro check <file|dir>` (recursive, sorted; exit 1 on errors);
  `fmt`/`lsp`/`run`/`build`/`emit` print "not implemented yet" and exit 2.
- `compiler/tests/fixtures.rs`: runs the real binary from the repo root on
  every pass/fail fixture; `UPDATE_SNAPSHOTS=1 cargo test` rewrites
  `.stderr` snapshots (all reviewed by eye). Also checks directory mode and
  the stub commands. A comment marks where a `.stdout`/`ouro run` check goes.
- Fixtures: 4 pass (`arithmetic`, `optionals`, `control_flow`,
  `strings_and_comments`), 14 fail (the 9 required plus `syntax_bad_dedent`,
  `syntax_fstring_expr`, `syntax_top_level_statement`,
  `syntax_unterminated_string`, `syntax_reserved_words`).

**How to see it**

    cargo run -p ouro -- check tests/fixtures/pass/      # silent, exit 0
    cargo run -p ouro -- check tests/fixtures/fail/      # every diagnostic
    cargo test                                           # 34 unit + 5 fixture tests

**Judgment calls**

- *One mistake, one diagnostic.* Beyond statement/declaration recovery:
  lexer `Error` tokens are never re-reported, and the parser stays silent on
  any logical line that contains one; the lexer reports at most one error per
  physical line; an orphan `elif`/`else` right after a failed statement is
  not reported again. I checked this by deleting every single character of
  every pass fixture (3,388 variants, no panics): 3,369 give at most one
  diagnostic, 16 give two, and 3 give three to five. The worst one comes
  from deleting a newline right after a block's `:`, which joins two
  lines into one.
- *Keep what later stages need.* A binding whose value fails to parse is
  still a `Let` (value `Error`), and a broken `return` is still a `Return`,
  so task 002 won't add "unknown name" or "missing return" on top of the
  syntax error. A broken `if`/`elif` condition skips to the `:` on that
  line and still parses the block. A failed branch's body is a single
  `StmtKind::Error`. A broken `def` header keeps the `Decl` (name and
  whatever parsed) with `header_error: true` and `body: None`.
- *Missing `:` before an indented block* (function header, `if`, `elif`,
  `else`) is reported once, and the body is parsed as if the colon were
  there.
- *Over-indented lines* are reported once ("unexpected indentation") and
  their statements join the enclosing block. *A dedent that matches no
  enclosing level* is reported once. The line joins the nearer of the two
  levels around it (the inner one on a tie, never the top level), and that
  block accepts the odd width from then on.
- *Unclosed brackets.* Inside brackets, a following line that is indented no
  deeper than the line that opened the bracket (and doesn't start with a
  closing bracket), or that starts with `def`/`return`/`pass`/`elif`/a
  reserved word, ends the bracket: "`(` was never closed" at the opener.
  Without this, one missing `)` swallows the rest of the file. The cost:
  continuation lines must be indented deeper than the opening line (the
  formatter's style anyway).
- *Tabs*: only the first tab-indented line is reported, with a note
  counting the others. A tab counts as 4 columns of width.
- *f-strings*: inside `{}`, the f-string's own quote ends the string (pre-3.12
  rule), so nested strings must use the other quote. Format specs `{x:>3}`
  get a "not supported" error. `{}` that is empty is an error.
- *Not supported (clear errors, no new syntax)*: single-line block bodies
  (`if x: return 1`), backslash continuations, `r`/`b`/`u` string prefixes,
  triple-quoted strings (not specially handled), generic `def f[T]`, tuple
  and list literals, nested `def`, top-level statements, and the v1 heads
  (`record`, `enum`, ...), which get "`record` declarations aren't
  supported yet".
- `type`, `match`, `case`, `record`, etc. are lexed as plain names in v0
  (Python treats `match`/`case`/`type` as soft keywords). The Python hard
  keywords that Ouro doesn't use, plus `import`/`from`/`as`/`except`/
  `async`/`await`, are reserved.
- Keyword arguments after positional ones: a positional argument after a
  keyword argument is a syntax error (as in Python).

## Notes for controller

- **`int` minimum literal.** `-9223372036854775808` can't be written: the
  lexer rejects `9223372036854775808` before unary minus is applied, as the
  task asked. Task 002 or later could special-case `-` applied to that literal.
- **For task 002:** treat `StmtKind::Error` as "may or may not return, binds
  nothing", `ExprKind::Error` as an unknown type, and a `Decl` with
  `header_error` as existing with an unknown signature (missing parameter
  types are `TypeExprKind::Error`). Report nothing more about any of them.
- Names bound inside a block whose header failed (`if <broken>` with no
  `:`) are lost with that block. They can't escape the block anyway, so this
  should not cause cascades.
- Expression statements accept any expression. "Only calls can stand alone"
  is left to the checker, which also needs the type for the discard rule.
