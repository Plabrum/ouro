# 003: tree-sitter-ouro grammar, queries, and Neovim setup

v0 milestone 2, editor half (`docs/v0.md` §2). Read `docs/v0.md` and
`docs/architecture.md` (Repository layout, Lexer, Parser, Testing strategy).
The compiler's parser (`compiler/src/syntax/`) is the reference for the
syntax; the tree-sitter grammar is separate and for the editor only.

`tree-sitter` CLI, `node`, `cc` and `nvim` 0.12 are installed. The machine is
headless: everything is verified with scripted `nvim --headless` runs.

## Build

1. `editors/tree-sitter-ouro/`: `grammar.js`, `src/scanner.c` (external
   scanner for INDENT/DEDENT/NEWLINE, Python-style: newlines ignored inside
   brackets, blank and comment-only lines produce nothing), and
   `queries/highlights.scm`, `indents.scm`, `folds.scm`. Cover the whole v0
   surface (see `docs/v0.md` "Language in v0" and the fixtures under
   `tests/fixtures/pass/`), including f-strings with embedded expressions and
   comments. Design the grammar so v1 forms (`record`, `enum`, `match`/`case`,
   list comprehensions, `contract`, `module ... implements`, `posting`,
   imports) slot in later without a rewrite, but **don't add them now**.
   Generated files (`src/parser.c` etc.): commit them, as tree-sitter grammars
   conventionally do, so Neovim users don't need the CLI. Keep `tree-sitter
   test` corpus tests in `test/corpus/`.
2. **Parity test** (a Rust integration test, or a script invoked by one, that
   `cargo test` runs): every `tests/fixtures/pass/*.ouro` (and later every
   `examples/**/*.ouro`) parses with the tree-sitter grammar with **no ERROR
   or MISSING nodes**. Make it fail with a clear message naming the file and
   position when it does. If the tree-sitter CLI isn't available, the test
   must fail loudly rather than silently pass (but allow
   `OURO_SKIP_TREE_SITTER=1` to skip explicitly). Also check that the
   committed `src/parser.c` is up to date with `grammar.js` (regenerate into
   a temp dir and diff, or similar) so grammar edits can't be forgotten.
3. `editors/nvim/`: a documented Neovim setup (`README.md` + a Lua file the
   user can `require` or copy): filetype detection for `.ouro`, registering
   the tree-sitter parser (built from `editors/tree-sitter-ouro`, using
   Neovim 0.12's built-in `vim.treesitter.language.add` with a path to a
   compiled `.so` — document the exact `cc` command or a `make` target that
   builds it), installing the queries, and a `vim.lsp.config('ouro', ...)` /
   `vim.lsp.enable('ouro')` block for `ouro lsp` (the server doesn't exist
   yet; task 006 adds it, so the LSP part can't be verified in this task).
   Highlight captures should use standard names (`@keyword`, `@function`,
   `@type`, `@type.builtin`, `@string`, `@comment`, `@number`, `@boolean`,
   `@constant.builtin`, `@operator`, `@variable.parameter`, ...).
4. **Headless Neovim check** (`editors/nvim/test/` + a script, run from a
   Rust test or a documented command — prefer a Rust test that is skipped
   with a clear message only if `nvim` is missing): open a fixture with
   `nvim --headless --clean -u editors/nvim/test/minimal_init.lua`, then
   assert that the parser loads, that `vim.treesitter.get_captures_at_pos`
   returns the expected capture at a few known positions (e.g. `def` →
   keyword, a function name → function, a string → string, a comment →
   comment), that `nvim_get_option_value('indentexpr')` uses treesitter and
   `GetIndent`-style calls give the right indent after a `:` line, and that
   folds exist for function bodies (`foldexpr` with `vim.treesitter.foldexpr()`
   and `foldlevel` at a body line > 0). Exit nonzero on failure.
   Use a temp dir under the worktree (gitignored) for the compiled `.so`.

## Done when

- `tree-sitter test` passes in `editors/tree-sitter-ouro`.
- The parity test passes for every pass fixture, and a deliberately broken
  copy of a fixture makes it fail (show this in a unit test or in your
  Result).
- The headless Neovim check passes: parser loads, highlights, indentation,
  folding.
- `editors/nvim/README.md` documents the setup from a fresh checkout, step
  by step.
- The standard "Done means" in `control/IMPLEMENTER.md` holds.

## Result

**What changed**

- `editors/tree-sitter-ouro/`:
  - `grammar.js` covers the whole v0 surface: `def` with typed parameters and
    return types; `T | None`, unions and `Name[T]` types; bindings, `_`
    discards, `return`, `pass`, `if`/`elif`/`else`; the compiler's full
    expression precedence ladder (conditional < or < and < not < comparison <
    additive < multiplicative < unary minus < `**` (right-associative,
    exponent may be negated) < postfix); calls with keyword arguments,
    attributes, and subscripts; numbers in every radix, `True`/`False`/`None`;
    strings, f-strings with interpolations, escapes, and comments.
  - The v1 extension points are `_declaration`, `_compound_statement`,
    `expression`/`_primary_expression`, and `_type`, all choices with one or
    a few entries for now.
  - `src/scanner.c` is an external scanner modelled on tree-sitter-python's.
    - It produces NEWLINE/INDENT/DEDENT. Newlines inside brackets are ignored
      because the grammar never asks for NEWLINE there. Blank and
      comment-only lines produce nothing, and a comment indented at block
      level stays inside the block.
    - It also produces string and f-string starts, literal runs and ends.
      Strings end on their own line, and in f-strings `{{` and `}}` are
      literal text.
  - Generated `src/` files are committed. The directory also has
    `test/corpus/` (24 cases), a `Makefile` (`make` builds
    `build/ouro.so`; `build/` is gitignored), and `tree-sitter.json`.
  - Queries:
    - `highlights.scm` uses standard capture names only.
    - `indents.scm` uses nvim-treesitter capture names: `@indent.begin`,
      `@indent.branch`, `@indent.dedent`.
    - `folds.scm` folds functions, if/elif/else, and multi-line parameter
      and argument lists.
- `editors/nvim/`:
  - `lua/ouro/init.lua` provides `require('ouro').setup()`. It handles
    filetype detection, `vim.treesitter.language.add` with the `.so` path,
    queries via `vim.treesitter.query.set`, highlighting, a tree-sitter
    `indentexpr`, `vim.treesitter.foldexpr()`, and the
    `vim.lsp.config('ouro')`/`vim.lsp.enable('ouro')` block.
  - `README.md` gives fresh-checkout steps and a manual alternative.
  - `test/minimal_init.lua` and `test/check.lua` are the headless check.
- `compiler/tests/editors.rs` runs from `cargo test` and has five tests:
  - **parity:** every `tests/fixtures/pass/*.ouro` and `examples/**/*.ouro`
    parses with no ERROR/MISSING nodes. Failures are reported as
    `file:line:col`.
  - **broken copy:** `parity_check_reports_a_broken_file` removes a header
    `:` and asserts the check reports the file and position.
  - **up to date:** `generated_parser_is_up_to_date` regenerates into a
    temp dir and diffs it against the committed `src/` files.
  - **corpus:** `tree-sitter test`.
  - **Neovim:** the headless check, skipped with a message only if `nvim`
    is missing.
  - The tree-sitter tests panic if the CLI is missing, unless
    `OURO_SKIP_TREE_SITTER=1` is set.

**How to see it working**

- `cargo test --test editors` (from the repo root).
- Or step by step:
  - `cd editors/tree-sitter-ouro && tree-sitter test`
  - `make -C editors/tree-sitter-ouro`
  - `nvim --headless --clean -u editors/nvim/test/minimal_init.lua -l editors/nvim/test/check.lua`
    prints `nvim check passed`.

What the headless check asserts:

- **Parser and highlighting:** the parser loads, the filetype is `ouro`,
  and the tree has no errors.
- **Captures:** 18 `get_captures_at_pos` checks (keyword, function,
  parameter, builtin type, string, escape, comment, number, float, boolean,
  `None`, operators, ternary `if`, and more).
- **Indentation:**
  - `indentexpr` uses `require'ouro'.indentexpr()`.
  - Typing `o` after `def ...:`, `if ...:`, `elif ...:`, `else:` and
    `return ...`, after a half-typed header with no body, and after an open
    `(` gives the right indent.
  - `gg=G` leaves every pass fixture unchanged, except the deliberately
    over-indented comment, which moves to block level.
- **Folding:** `foldexpr` is treesitter's, `foldlevel` is greater than 0 on
  body lines, and an `if` body is folded deeper than its function body.

Checks I verified by breaking things on purpose:

- With the colon rule removed from `indentexpr`, the Neovim check fails.
- A grammar edit without regenerating makes the up-to-date test fail.
- Without `tree-sitter` on `PATH`, the parity test fails with an install
  hint.
- `OURO_SKIP_TREE_SITTER=1` skips the tree-sitter tests explicitly.

**Judgment calls**

- **Own `indentexpr`:** Neovim 0.12 has no built-in tree-sitter
  indentexpr, only `foldexpr`, so `lua/ouro/init.lua` provides one.
  - It runs the `indents.scm` query.
  - Lines that already have code are indented by their innermost enclosing
    `@indent.begin` node.
  - Empty lines (just opened) are indented from the last code token on the
    line above: `:` adds a level, `(` adds a level, and after
    `return`/`pass` the line dedents.
  - It doesn't depend on nvim-treesitter.
- **Permissive comparisons:** the grammar accepts chained comparisons; the
  compiler rejects them with a guiding error. Being permissive keeps
  highlighting intact.
- **Escapes:** only the escapes the compiler accepts are `escape_sequence`
  tokens; anything else is an ERROR.
- **LSP:** `vim.lsp.enable('ouro')` only runs when `ouro` is executable,
  so the config doesn't error before task 006. The test passes
  `lsp = false`.
- **Build output:** test builds go to `editors/tree-sitter-ouro/build/`
  (gitignored), under per-process temp names renamed into place.

## Notes for controller

- **Make wrapper:** in this environment `make` is a shell function that
  reported "no Makefile found upwards" for `make -C`. `/usr/bin/make -C
  editors/tree-sitter-ouro` works, and the documented command is fine on a
  normal machine.
- **`tree-sitter test` cache:** the corpus test compiles the parser into the
  tree-sitter CLI's own cache (`~/.cache/tree-sitter`), outside the
  worktree.
