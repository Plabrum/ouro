# 011a: Compiler: enums, `match`, patterns, exhaustiveness

Read `control/tasks/011-enums-match.md` in full: it is the spec. Do **only part 011a** as described in its "Controller split" section. Write your `## Result` at the bottom of this file, not the spec file.

## Note from the controller

Lists and tuples (task 012) are being merged into `mvp` while you work. Do
enums, `match` and exhaustiveness for everything else first; then `git merge
mvp` and add list patterns (`[]`, `[first, *rest]`) and tuple patterns. If
012 still hasn't landed when you're otherwise done, say so in your Result
and stop: the controller will hand the list/tuple patterns to a follow-up.

## Result

Compiler support for enums, `match`/`case`, every pattern form (including
list and tuple patterns), exhaustiveness and reachability. Task 012 had
landed on `mvp`, so I merged it (`git merge mvp`, two small conflicts in
`resolve.rs` and `codegen/rust.rs`) and did the list/tuple patterns too.

**What changed**
- `syntax/`: `enum` declarations (unit and payload cases, `implements Eq`),
  `match`/`case` statements (contextual keywords: `match` and `case` are
  still ordinary names elsewhere), patterns: literals (incl. negative),
  `None`, `_`, bindings, constructors with positional/named sub-patterns,
  or-patterns, `as`, parentheses, tuple patterns, list patterns
  (`[]`, `[a, b]`, `[first, *rest]`, `[*_]`), guards. Error recovery per arm.
- `sema/resolve.rs`: enums are types; each arm is a scope for its pattern's
  bindings; or-pattern alternatives share one local per name; an unknown
  name that is a case of an enum gets "write `Shape.Circle`".
- `sema/check.rs`: `TypeKind::Enum`, capitalization rule (types and cases),
  duplicate cases/fields, `implements Eq` (payloads checked), qualified
  construction and unit cases, `match` checking, narrowing (a non-`None`
  arm, or any arm after `case None:`, narrows the scrutinee path; a
  binding after `case None:` has type `T`), return-path analysis through
  `match` (`sema/flow.rs`).
- `sema/exhaust.rs` (new): Maranget usefulness over constructors, `None`,
  booleans, ints/strs (need a wildcard), tuples and lists. Lists are
  `Nil`/`Cons`, so `[a, b, *rest]` is `Cons(a, Cons(b, rest))`. Missing
  cases show an example (`Rect(_, _)`, `[_, *_]`); guarded arms don't count
  as handling; unreachable arms are errors on the arm.
- `codegen/rust.rs`: see judgment calls.
- `lsp/nav.rs`, `fmt/mod.rs`: just enough to compile and not corrupt code
  (hover/go-to-definition on cases; enums and `match` are kept verbatim by
  the formatter). Real editor work is 011c.

**How to see it working**
- `cargo run -- run tests/fixtures/pass/enum_basic.ouro` (and the others below).
- Pass: `enum_basic`, `match_patterns` (literals, nesting, or, `as`, guards,
  record patterns), `match_optional` (the `decisions.md` example),
  `recursive_enum`, `list_patterns`, `tuple_patterns`.
- Fail: `match_missing_case`, `match_unreachable_arm`,
  `match_guard_not_exhaustive`, `enum_unqualified_constructor`,
  `enum_lowercase_variant`, `enum_unknown_variant`, `pattern_wrong_type`,
  `enum_eq_not_implemented`, `list_pattern_not_exhaustive`.
- Unit tests: `sema/exhaust.rs`, `sema/check.rs` (`enum_*`, `match_*`,
  `pattern_*`, `list_and_tuple_patterns`), `syntax/parser.rs`.
- `cargo test`, `cargo clippy --all-targets -- -D warnings` and
  `cargo fmt --check` are clean; examples pass.

**Judgment calls**
- **Enum representation.** Every enum is `struct e_Name(Rc<d_Name>)` around a
  Rust enum `d_Name` with `c_Case` variants, instead of a bare Rust enum with
  `Rc` only on recursive fields. Recursion (including through `T | None` and
  mutual recursion) and cloning then need no analysis, at the cost of one
  allocation per value. Easy to change later: it is all in `enum_decl`,
  `build_variant` and `pat_code`.
- **`match` codegen.** Rust patterns can't see through the `Rc`, so a match
  is a labeled block `'__mN: { ... }` of `if <tests> { bindings; [if guard]
  body; break }` per arm, `unreachable!()` at the end. Tail-call loops are now
  labeled (`'__tail`) because an unlabeled `continue` can't cross a labeled
  block. An or-pattern that binds names is expanded into one attempt per
  alternative (body duplicated); one that binds nothing is a single `||` test.
- **Tails of list patterns** copy (`as_slice()[1..].to_vec()`), so
  `[first, *rest]` recursion is O(n²) in the list length. A runtime slice
  view would fix it; not done (out of scope).
- **Pattern rules I had to pick:** positional sub-patterns must list every
  field (use `_`); named ones may omit fields (so `Invoice(state=Draft)`
  works for records and enums); record patterns are named-only; `Empty()` is
  accepted for a unit case; `*rest` must be last; a qualified pattern
  (`Shape.Circle`) is a parse error that says to drop the `Shape.`; float
  literals are rejected as patterns (not `Eq`). Parser recovery in a function
  suppresses exhaustiveness errors there.
- **Capitalization** is enforced for every user-defined type name (records,
  newtypes, aliases, enums) and for cases.
- Enum values (`enum Account(str)`), `.value` and `from_value`: **skipped**,
  no example needs them (the parser says "enums with values aren't supported
  yet"). Generic enums: "aren't supported yet" (011b).
- **Editor test allowlist.** The tree-sitter parity test and the nvim `gg=G`
  indent check run over every `pass/` fixture, and the grammar has no `enum`
  or `match` yet, so I added a `PENDING_011C` list (`compiler/tests/editors.rs`)
  and a matching `pending` table (`editors/nvim/test/check.lua`) naming the six
  new fixtures. **011c should delete both and the fixtures must then pass.**
- The new commit trailers use `Claude Opus 5.5`, as `IMPLEMENTER.md` says.

## Notes for controller
- `Ok`/`Err` unqualified constructors, `except`, generics: 011b.
- Formatter is a stopgap (`Formatter::verbatim`) for enums and `match`; 011c
  needs the real layout, including comments inside them.
- Hover on pattern bindings and go-to-definition from a pattern's case name
  exist only partially (`MemberRef::Variant` is recorded for patterns and
  constructions, so 011c has the data); sub-pattern field names in named
  patterns are not recorded in `member_refs`.
