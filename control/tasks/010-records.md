# 010: Records, newtypes, and type aliases (full stack)

First slice of v1 milestone 2 (`docs/v1.md` §2). **v1 rule:** a language
feature is done only when the compiler, the tree-sitter grammar, the
formatter and the language server all support it. Read `docs/decisions.md`
(Records; Aliases and distinct types; Equality; Calls and construction) and
`docs/architecture.md` (Types, Subtyping, Lowering: Records and methods,
newtypes erased).

## Language (exactly what the docs specify; nothing more)

- `record Name:` / `record Name implements Eq:` with typed fields, optional
  constant defaults (literals or `None`; enum cases come with task 011),
  methods `def m(self, ...) -> T:` and properties `property p(self) -> T:`.
  `self` is explicit and untyped in the header (its type is the record).
- Construction with **named fields only**: `Invoice(id=..., total=...)`.
  Missing field without default, unknown field, duplicate field, wrong type,
  and positional arguments are errors at the call. A `T | None` field still
  requires an argument unless it has a default; explicit `None` is valid.
- Field access `r.f`; property access `r.p` (no parens; recomputed each
  time, never narrowed); method calls `r.m(x)` and `Record.m(r, x)` are the
  same call. Fields cannot be reassigned (there is no assignment syntax for
  it anyway; `r.f = 1` gets a guiding "records are immutable; use
  `replace(r, f=1)`" error).
- `replace(r, f=v, ...)`: checked like a constructor (fields must exist,
  types match), returns a new record.
- `implements Eq`: generated field-by-field `==`; every field type must be
  `Eq`, otherwise an error at `implements Eq` with a secondary label on the
  offending field. `==` on a record that doesn't implement `Eq` is an error.
- Nominal: two records with identical fields are different types.
- Narrowing applies to stored-field paths (`if inv.approved_on is not None:`
  narrows `inv.approved_on` inside), never to properties.
- `newtype InvoiceId = str` (decisions.md only gives the working name
  `newtype`; the controller has decided this exact spelling, mirroring
  `type X = ...`): construct with `InvoiceId("inv-1")`, unwrap with `id.value`.
  Never a subtype of its base; inherits `Eq` (and `Ord` for ordering
  operators) from its base. An `OrderId` is never accepted for an
  `InvoiceId`.
- `type LookupKey = tuple[str, str]` style transparent aliases (only the
  types that exist so far; tuples come later, so test aliases with e.g.
  `type Cents = int` and `type MaybeName = str | None`).
- Printing: `print` and f-strings still take only the printable scalar
  types. Printing a record is an error; printing a newtype is an error whose
  note suggests `.value`.
- Records may refer to each other and to themselves only through
  `T | None` or (later) lists; a directly self-containing record is an error
  ("would be infinitely large").

## Every layer

- Parser + AST (the generic `Decl` shape), resolver, checker, codegen
  (architecture.md: `struct R(Rc<RData>)`, newtypes erased), runtime if
  needed.
- tree-sitter grammar + highlight/indent/fold queries; parity test covers
  the new fixtures.
- Formatter: records, fields with defaults, methods, properties, `replace`
  calls, newtype/alias declarations; idempotence + comment tests pass.
- LSP: hover on a field access shows the field's type; hover on a record
  name shows its declaration header; go-to-definition from a field use or
  constructor keyword to the field declaration, and from a type name to the
  record/newtype/alias.

## Fixtures

- `pass/`: `records_basic` (construct, read, methods, properties, `replace`,
  Eq), `record_optional_fields` (the three v1 pass-condition cases: explicit
  `None` valid, omitted with `= None` default applies, omitted without
  default fails — the last one in `fail/`), `newtypes`, `aliases`,
  `record_field_narrowing`. All with `.stdout`.
- `fail/`: `record_missing_field`, `record_wrong_field_type`,
  `record_unknown_field`, `record_positional_construction`,
  `record_nominal_mismatch` (identical fields, different record),
  `record_optional_field_omitted`, `record_field_reassign`,
  `record_eq_non_eq_field` (a `float` field + `implements Eq`),
  `record_eq_not_implemented`, `newtype_mix` (OrderId for InvoiceId),
  `newtype_not_base` (InvoiceId where str expected, note suggests `.value`),
  `replace_unknown_field`, `property_not_narrowed`,
  `record_add_required_field` (a record gets a new required field: the
  error lists every constructor site that needs updating — one diagnostic
  per site is fine).

## Done when

- The v1 M2 pass conditions about records hold (construct/read; fields not
  reassignable; missing field / wrong type / different named record fail;
  `T | None` field rules; adding a required field identifies constructor
  sites), each proved by a named fixture listed in your Result.
- All four layers support the feature, with tests.
- The standard "Done means" in `control/IMPLEMENTER.md` holds.

## Result

Records, newtypes and type aliases work in all four layers: compiler,
tree-sitter grammar (with highlight, indent and fold queries), formatter, and
language server.

**What changed**

- **AST/parser** (`syntax/ast.rs`, `parser.rs`): `DeclHead` gains `Record`,
  `Property`, `Newtype`, `Type`. `Decl` gains `value` (the `= T` of
  `newtype`/`type`) and `members` (a record's `Member::Field` /
  `Member::Decl`, in source order). `Param.ty` is `Option`, `None` only for a
  method's bare `self`. `record`, `newtype`, `type`, `property` and
  `implements` stay soft keywords: they start a declaration only at the start
  of a top-level line (or, for `property`, a record member) followed by a
  name, and are ordinary names everywhere else. Errors recover per member,
  and a record without a body no longer swallows the next declaration.
  `r.f = v` reports "records are immutable, so a field can't be reassigned"
  with the note "make an updated copy with `replace(r, f=v)`".
- **Resolver** (`sema/resolve.rs`): `FuncId` now numbers every function,
  method and property (`Resolution::func_locs`, `func_decl()`); types get a
  `DefId` (`types`, `type_decls`, `type_decl()`); `Res::Type`,
  `Builtin::Replace`. Functions and types share one top-level namespace, and
  a local can't shadow a type name.
- **Types** (`sema/types.rs`): `Type::Named(DefId, Arc<str>)` (the name is
  only for messages; equality is by `DefId`). `is_eq` asks the caller about
  named types.
- **Checker** (`sema/check.rs`): a type-declaration phase builds
  `Typed::types` (aliases expanded with cycle detection, newtype bases with
  self-reference detection, record fields with constant defaults checked,
  duplicate members, `implements Eq` with a label on each non-`Eq` field,
  "would be infinitely large" once per cycle of directly self-containing
  records, also through newtypes). Then construction (named fields only;
  missing / unknown / duplicate / wrong-type field), `replace`, field and
  property access, `.value`, method calls (`inv.m(x)` and `Invoice.m(inv, x)`
  check against the same signature), newtype wrapping, `==` on records
  (needs `implements Eq`) and newtypes (base's `Eq`), `<`... on newtypes over
  `int`/`float`/`str`. Narrowing works on paths (a local plus stored fields
  or `.value`), never through a property; a property that might be `None`
  gets a note saying why the check didn't narrow it. Mismatch notes explain
  nominal types ("different records, even if their fields are the same",
  "distinct types, even though both are based on `str`", "unwrap it with
  `id.value`", "wrap the value with `InvoiceId(...)`"). New side tables:
  `accesses`, `calls`, `member_refs`, `type_refs`.
- **Codegen** (`codegen/rust.rs`): a record is `struct r_R(Rc<d_R>)` plus
  `struct d_R { fields }`, both `#[derive(PartialEq)]` when it implements
  `Eq`; methods and properties are associated functions of `r_R` (so their
  names can't collide). Construction and `replace` are struct literals with
  fields in argument order (so evaluation stays in source order) and then
  defaults / copied fields. Newtypes are erased. Narrowed field paths
  `.unwrap()` like narrowed locals.
- **Formatter** (`fmt/mod.rs`): records (header, members, comments),
  fields with defaults, methods, properties, `self`, `newtype`/`type`.
  Methods and properties are always set off by one blank line (as Black
  does in a class); blank lines between fields are kept (at most one).
  Adjacent one-line `newtype`/`type` declarations keep 0–2 blank lines as
  written instead of being forced apart by two.
- **LSP** (`lsp/nav.rs`): hover on a field access/declaration/constructor or
  `replace` keyword shows `total: int`; on a property or method its
  signature (`property doubled(self) -> int`); on a type name anywhere
  (annotation, constructor call, declaration) its header (`record Invoice
  implements Eq`, `newtype InvoiceId = str`, `type Cents = int`).
  Go-to-definition from a field use or constructor/`replace` keyword to the
  field, from a method/property use to its declaration, from a type name to
  the record/newtype/alias, and from a method's keyword argument to the
  parameter.
- **tree-sitter** (`editors/tree-sitter-ouro`): `record_definition`
  (`implements_clause`, `record_body`, `field_declaration`,
  `property_definition`), `newtype_definition`, `type_alias`, optional
  parameter type; new corpus file `test/corpus/records.txt`; highlights
  (`@keyword.type`, `@type.definition`, `@variable.member` fields,
  `@function.method`, `self` as `@variable.builtin`, capitalized calls as
  `@constructor`, `replace` as a built-in), indents and folds.

**Pass conditions → fixtures**

| v1 M2 condition | Fixture |
|---|---|
| construct and read a record | `pass/records_basic` |
| fields can't be reassigned | `fail/record_field_reassign` |
| omitting a field without a default fails | `fail/record_missing_field` |
| a value of the wrong type fails | `fail/record_wrong_field_type` |
| a different named record with identical fields fails | `fail/record_nominal_mismatch` |
| explicit `None` valid; omitted `= None` default applies | `pass/record_optional_fields` |
| `T \| None` field without default still required | `fail/record_optional_field_omitted` |
| adding a required field identifies constructor sites | `fail/record_add_required_field` (one diagnostic per site, `replace` sites untouched) |

The other listed fixtures: `pass/newtypes`, `pass/aliases`,
`pass/record_field_narrowing`; `fail/record_unknown_field`,
`record_positional_construction`, `record_eq_non_eq_field`,
`record_eq_not_implemented`, `newtype_mix`, `newtype_not_base` (also prints
a newtype: note suggests `.value`), `replace_unknown_field`,
`property_not_narrowed`. One existing snapshot changed on purpose:
`fail/syntax_top_level_statement.stderr` now lists `record`, `newtype` and
`type` as declarations.

**Tests per layer**

- Compiler: the fixtures above; unit tests `syntax::parser::tests::{records,
  newtypes_and_aliases, self_needs_a_type_outside_records,
  record_errors_recover_per_member, assigning_a_field_suggests_replace}`,
  `sema::check::tests::{records_check, records_are_nominal,
  record_declarations, self_containing_records, newtypes_check,
  aliases_check, field_paths_narrow_and_properties_do_not,
  names_and_types_share_a_namespace}`,
  `sema::unused::tests::methods_are_checked_but_never_reported_unused`.
- tree-sitter: parity covers the new pass fixtures; corpus
  `records.txt`; `editors/nvim/test/check.lua` checks record/newtype/alias
  highlights, new-line indentation inside a record and a property, and
  record folding (I checked these fail when the expectations are wrong).
- Formatter: `tests/fmt/records.{in,out}.ouro` (comments in the header,
  before/after fields and methods, at the end of a record, long `replace`
  call); the idempotence/AST/comment-placement test now also walks record
  bodies and method bodies.
- LSP: `lsp::nav::tests::{hover_on_records_fields_and_types,
  definition_from_fields_and_type_names}` and, over stdio,
  `tests/lsp.rs::records_hover_and_definition`. `no_panic_on_any_prefix`
  covers every prefix of the new fixtures.

By hand: `ouro run tests/fixtures/pass/records_basic.ouro`,
`ouro check tests/fixtures/fail/record_add_required_field.ouro`.

`cargo test`, `cargo clippy --all-targets -- -D warnings` and
`cargo fmt --check` are clean; the examples still pass.

**Judgment calls**

- Messages: "missing field `x` in `Invoice(...)`" (labels on each missing
  field's declaration; the note for a `T | None` field says to pass `x=None`
  or declare `= None`); "`Invoice` must be constructed with named fields"
  (one error at the first positional argument, and no missing-field error on
  top); "`Invoice` has no field named `x`" with did-you-mean.
- `self` written with a type in a method is an error ("`self` is written
  without a type"); a method or property whose first parameter isn't `self`
  is an error; a property with parameters besides `self` is an error. Such a
  member's calls aren't checked further (no cascades).
- `Record.m(x, ...)` works for methods only; `Record.p(x)` for a property
  and `x.p()` are errors that say to read it without parentheses.
- A type alias can't be called (`Cents(5)`), and `newtype`/alias names
  can't be used as values. A newtype is constructed with one argument,
  positional or `value=`.
- Default values are constants: literals, a negated number literal, or
  `None` (enum cases come with 011). A non-constant default is an error at
  the default.
- `implements` accepts only `Eq`; `Ord`/`Hash` get a note that ordering and
  hashing aren't generated for records yet.
- A record must have at least one member line (no `pass` body).
- A newtype's base may be any type, including another newtype or an
  optional; one defined in terms of itself (also through optionals) is an
  error, since it erases to its base.
- Arithmetic doesn't carry over to newtypes (`Cents(1) + Cents(2)` is an
  error; unwrap with `.value`). Only `Eq` and ordering are inherited, as the
  task says.
- Methods are generated as `fn f_m(v_self: r_R, ...)` (by value, like every
  other generated function) rather than `self_: &R` as `architecture.md`
  sketches; a record value is one `Rc`, so passing it costs a clone at most.
- Methods and properties are never reported as unused functions.

## Notes for controller

- An unclosed `(` anywhere makes the lexer join every following line into
  it, so the rest of the file produces no further diagnostics (existing
  behaviour; it also hides errors in later records).
- `ouro fmt` takes exactly one path (`ouro fmt tests/fixtures/pass
  tests/fixtures/fail` is a usage error).
- `architecture.md` "Lowering: Records and methods" sketches methods as
  `impl R { fn m(self_: &R, ...) }`; the implementation passes `self` by
  value (see judgment calls). Worth aligning the doc or the code.
