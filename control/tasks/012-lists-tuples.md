# 012: Lists, tuples, and comprehensions (full stack)

Third slice of v1 milestone 2. **v1 rule:** done only when compiler,
tree-sitter grammar, formatter and language server all support it. Read
`docs/decisions.md` (Lists and tuples; Numbers → data-dependent lookups;
Equality) and `docs/architecture.md` (Desugaring: comprehensions, list
concat; Lowering: `ouro_rt::List`).

## Language (exactly what the docs specify)

- `list[T]` literals `[a, b, c]`; empty `[]` needs a type from context,
  otherwise an error asking for an annotation.
- `+` concatenates lists. `len(xs) -> int`. `sum(xs)` on `list[int]` /
  `list[float]` (empty → `0` / `0.0`; element type must be known).
- Indexing `xs[i]` returns `T | None` (decisions.md "Data-dependent
  lookups"). A negative or too-large index gives `None`; there is no
  Python-style negative indexing (controller decision, recorded in
  decisions.md). `max(xs)` and `min(xs)` on `list[int]`, `list[float]`,
  `list[str]` return `T | None`. Skip `first` (no signature in the docs).
- List comprehensions with `if` filters and multiple `for` clauses:
  `[f(x, y) for x in xs for y in ys if p(x)]`. Bound names follow the
  no-shadowing rule and don't escape. One IR node; codegen emits an iterator
  chain (`flat_map` for multiple `for`s).
- `range(stop)` and `range(start, stop)` return `list[int]`
  (controller decision, recorded in decisions.md: the examples need `[0..n)`
  without hand-written recursion).
- `list[T]` is `Eq` when `T` is. Lists are covariant (immutable).
- `tuple[A, B]`: construction `(a, b)` and `Eq` when every element is.
  (Tuple and list *patterns* need `match`, which task 011 builds; they are
  part of 011, not this task.) Tuple element access is not
  specified: don't add `t[0]`; destructure with `match`. If an example
  later needs destructuring bindings (`(a, b) = t`), that's a request, not
  part of this task.
- `for` in comprehensions is the only `for`; the `for` statement keeps its
  guiding error.
- Printing lists: not specified. Leave `print` scalar-only.

## Every layer

- Parser/AST, checker, exhaustiveness, codegen, runtime `List<T>` (wrapping
  `Rc<[T]>`), `range`, `len`, `sum`, `max`, `min`.
- tree-sitter grammar + queries; parity.
- Formatter: list literals and comprehensions break one item / clause per
  line when too long; idempotence/comment tests.
- LSP: hover on a comprehension variable shows its element type.

## Fixtures

- `pass/`: `lists_basic`, `list_index_optional`, `comprehensions` (filters,
  two `for`s),
  `tuples`, `sum_empty` (both `0` and `0.0`), `range_basic`, `list_eq`.
- `fail/`: `empty_list_no_type`, `list_index_used_as_int`,
  `list_mixed_types`, `sum_of_str`,
  `comprehension_shadowing`, `tuple_index` (guiding error suggesting
  `match`), `list_float_eq`.
- A performance smoke test: build a list of 100,000 ints by comprehension
  and sum it; record time in your Result.

## Done when

- All listed fixtures pass; all four layers support every new form.
- The standard "Done means" in `control/IMPLEMENTER.md` holds.

## Note from the controller

Task 010 (records) is running in parallel and touches the same files. Before
you finish, `git merge mvp` into your branch, resolve conflicts, and make the
full suite green on the merged result.

## Result

Lists, tuples and comprehensions work across compiler, tree-sitter, formatter
and LSP. Done by two implementers: the first built the parser/checker/codegen/
runtime/grammar/LSP hover (committed as WIP at a usage limit); 012b audited it,
found those layers complete, and added everything that was missing.

What changed (whole task):
- `list[T]` literals, `+`, `len`, `sum`, `max`/`min` (`T | None`), `xs[i]`
  returning `T | None` (negative/out of range → `None`), `range`, list
  comprehensions (`if` filters, several `for`s, no-shadowing, names don't
  escape), `tuple[A, B]` construction and `Eq`; runtime `List<T>` over `Rc<[T]>`.
- Tree-sitter: `list`, `tuple`, `list_comprehension`, clauses; new corpus
  `test/corpus/lists.txt`; `tuple` highlighted as a builtin type; folds/indents
  for the new bracketed nodes. Parity passes on every fixture.
- Formatter: one item/clause per line when too long, comments kept; new cases
  `tests/fmt/lists`, `tests/fmt/list_comments`.
- LSP: hover on a comprehension variable shows its element type (unit test in
  `lsp/nav.rs`).
- Fixtures: all listed `pass/` and `fail/` ones plus `pass/list_perf`; every
  `.stdout`/`.stderr` generated and reviewed by eye (arithmetic checked by hand).

See it working: `cargo test`; `ouro run tests/fixtures/pass/comprehensions.ouro`.

Performance smoke test (`pass/list_perf`): 100,000-element comprehension plus
two sums runs in ~0.005 s (`time` on the binary from `ouro build`).

Judgment calls:
- `len` now accepts lists as well as `str`, so the existing
  `fail/len_wrong_argument.stderr` snapshot changed (messages now say
  "takes a `str` or a list" / "takes exactly one argument"). Reviewed; the new
  text is as clear as the old.
- `tests/fmt/list_comments` includes `print(xs, ys)` — fmt-only input, never run.
- `git merge mvp` was trivial: `mvp` held only control/doc changes, no records
  code yet (task 010 not merged there). Re-merge will be needed when it lands;
  regenerate `src/parser.c` from `grammar.js` rather than hand-merging.
- A stale `tree-sitter` build cache once made `tree-sitter parse` report errors
  on valid input; `tree-sitter generate` fixed it, with no source change.
- Merged `mvp` again after task 010 (records) landed: resolved conflicts in codegen/check/resolve keeping both sides, regenerated tree-sitter `parser.c`/`node-types.json` from the merged grammar; full suite, clippy and fmt green (records and lists work together, e.g. comprehensions over a `list[Item]`).
