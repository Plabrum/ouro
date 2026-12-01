# 011c: Editor layers for enums, match, generics, except

Read `control/tasks/011-enums-match.md` in full: it is the spec. Do **only part 011c** as described in its "Controller split" section. Write your `## Result` at the bottom of this file, not the spec file.

## Note from the controller

011a and 011b are on `mvp`; read their Result sections in
`control/tasks/011a-enums.md` and `011b-enums.md` for what exists
(stopgaps: the formatter currently keeps enums/`match` verbatim; LSP has
basic hover on cases). Also fix request 016: the tree-sitter grammar
rejects list patterns (`case []:`, `case [first, *rest]:`). After this task,
**every** pass fixture and example must be in the tree-sitter parity and
formatter test sweeps; if any are excluded by a pending list for 011 work,
remove them from it. Task 014a (contracts) runs in parallel in the compiler;
`git merge mvp` before you finish.

## Result

Editor layers for enums, `match`/`case`, patterns, generics and `except`.
Request 016 (list patterns) is fixed. `git merge mvp` is done (conflicts in
`fmt/mod.rs`, `tests/editors.rs`, `check.lua` resolved; 014b's `contract_basic`
stays on a pending list for its own grammar work).

**Tree-sitter** (`editors/tree-sitter-ouro`, `parser.c` regenerated)
- Grammar: `enum_definition` (`enum_case`, `case_fields`), `type_parameters`
  on `def`/`record`/`enum` (`[T, U: Eq]`), `match_statement` / `case_clause`
  / `guard`, patterns (`or_pattern`, `as_pattern`, `constructor_pattern`
  with `keyword_pattern`, `tuple_pattern`, `list_pattern` with
  `rest_pattern`, `negative_pattern`, literals), and `except_binding` /
  `except_clause` (block or one-line form).
- Queries: constructors are `@constructor` (`Shape.Circle(...)`,
  `Account.X`, `Ok(...)`, cases in `enum` bodies, capitalized names in
  patterns); `enum`, `match`, `case`, `except`, `as` keywords; `case` guard
  `if`; type parameters; indent and fold rules for the new nodes.
- Corpus tests `test/corpus/enums.txt` and `match.txt`.
- Parity: `PENDING_011C` / `PENDING_011C_EXAMPLES` (editors.rs), the `interest`
  filter (examples.rs) and the nvim `pending` entries are deleted; every pass
  fixture and example is in the parity, formatter and nvim `gg=G` sweeps (except
  014b's `contract_basic`).
- nvim: new highlight and indent checks; the indent heuristic no longer
  dedents after a one-line `except: return None`.

**Formatter** (`compiler/src/fmt/mod.rs`): real layout for enums (cases
one per line, payload lists break like arguments, blank lines and comments
kept), type parameters, `match`/`case` (patterns normalized: spacing, quotes,
number literals; guards), and `except` (block form kept; a one-line
`except: stmt` stays one line). No more verbatim stopgap for these. Comments
inside a pattern or type-parameter list are kept by writing that bracket as
it was. `tests/fmt/enums`, `match`, `except`, `bracket_comments` cases; the
sweep test (idempotence, AST, comment placement) covers all fixtures.
`enum_lifecycle.ouro` had one 89-column line the verbatim stopgap had left;
reformatted.

**LSP** (`lsp/nav.rs`): hover and go-to-definition on enum cases at the
declaration, in constructions and in patterns; payload field names in
patterns and in `Shape.Circle(radius=2)`; record patterns (the record and
its fields; the checker now records `type_refs` for a record pattern's
name); `Ok`/`Err` (hover `Result.Ok(value: int)`, with the instantiated
payload; no definition since the prelude has no file); generic signatures
(`def identity[T](x: T) -> T` at the declaration, `def identity(x: int) ->
int` at an instantiated call); generic type headers (`enum Result[T, E]`).
Unit tests in `nav.rs`, wire test `enums_and_generics_hover_and_definition`.

**Judgment calls**
- In tree-sitter `match`/`enum`/`except` are keywords at the start of a
  statement/declaration, so a variable called `match` used as an expression
  statement start would mis-highlight (the compiler treats them as
  contextual). Same trade-off the grammar already makes for `record`/`type`.
- Patterns are never line-broken by the formatter (one line, however long).
- Hover for a pattern's case name doesn't instantiate generics (the scrutinee
  type isn't recorded); constructions do.

## Notes for controller
- One run of the full `cargo test` showed `tree_sitter_corpus` failing; it
  passed on every rerun (3x alone, and the full suite). Looks like a race on
  the shared `tree-sitter` build cache when test binaries overlap; not
  reproduced.
