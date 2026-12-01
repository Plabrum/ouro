# 014: Contracts, `module ... implements`, the `posting` form, and catalogs

v1 milestone 3 (`docs/v1.md` §3). **v1 rule:** done only when compiler,
tree-sitter grammar, formatter and language server all support it. Records,
enums, generics, `Result`, lists and modules already exist. Read
`docs/v1.md` §3, `docs/decisions.md` (Contracts and implementations; The
`posting` form; Calls and construction → dot call) and
`docs/architecture.md` (Contracts and implementations; `posting` and
descriptors). Settled: building a catalog returns
`Result[PostingCatalog[S], DuplicateRuleId]`.

## Language (exactly what the docs specify)

- `contract Name[T]:` with required constants (`id: str`), required hooks
  (`def hook(source: T) -> R` with no body) and default hooks (with a body,
  calling other hooks through `Self.hook(...)` / `Self.id`). Contract values
  are never `Eq`.
- `module X implements Contract[Arg]:` — a named, stateless implementation:
  constants `id = "..."`, hooks; conformance checks (every required hook
  and constant present, signatures match after substitution, no extra
  hooks) with errors at the implementation's declaration or the specific
  hook. `X.hook(...)` direct calls; `X` used as a value has type
  `Contract[Arg]`. Generic functions can take contract values
  (`def diff[S](rule: PostingRule[S], ...)`).
- `posting X(Source):` — compiler-defined form, available **only** when
  `from ledger import posting` is in scope. It checks against the
  `PostingRule` contract declared in the project's `ledger` module (ordinary
  Ouro source — the ledger platform code lives in the example app or a
  fixture, not in the compiler). It binds the source type once, infers hook
  signatures from the contract (annotations optional, must match when
  written), requires an explicit `id` that is a string literal, and
  generates exactly one extra member `X.descriptor` of type
  `PostingDescriptor[Source]`. Errors inside the expansion point at the
  `posting` declaration or the hook.
- `PostingDescriptor[S]`, `PostingCatalog[S]`, `DuplicateRuleId` and the
  catalog's build/lookup/iteration/dispatch are **ordinary Ouro code** in
  the ledger platform module, per architecture.md. You will need to write a
  minimal ledger platform module for fixtures; task 015 writes the real one
  in `examples/ledger/`. Keep the fixture version small.
- If anything here needs a compiler feature that the docs don't specify
  (e.g. calling a hook through a value stored in a record field), use the
  architecture.md lowering; if still unclear, write it under `## Blocked`.

## Controller split

Two sessions: **014a** does the compiler (parser/AST, resolution, checking,
codegen, runtime, CLI) with every fixture listed below. **014b** does the
editor layers in "Every layer" (tree-sitter grammar + queries + parity,
formatter, LSP) for the same features. Your session's task file says which.

## Every layer

- Parser/AST (generic `Decl` with `relation`), resolver, conformance
  checks (`sema/contracts.rs`), desugaring of `posting`
  (`sema/desugar.rs`), codegen (struct of fn pointers + constants;
  architecture.md).
- tree-sitter: `contract`, `module ... implements`, `posting` (highlight
  `posting` as `@keyword`).
- Formatter for all new forms.
- LSP: go-to-definition from a hook in a `posting`/`module` to the hook
  declaration in the contract; from `X.descriptor` to `posting X`; hover on
  a hook shows the contract's signature with `Source` substituted.

## Fixtures (multi-file where needed)

- `pass/`: `contract_basic` (a non-ledger contract with a default hook using
  `Self`), `posting_basic` (`InvoiceRecognition` with both hooks, through
  `from ledger import posting`), `posting_two_rules` (two rules for
  `Invoice`, separate catalog entries, enumerate / look up / dispatch),
  `catalog_isolation` (two app values with different catalogs only run
  their own rules; importing a rule module registers nothing),
  `catalog_duplicate_id` (building returns `Err(DuplicateRuleId(...))`,
  handled by the app).
- `fail/`: `posting_missing_entries`, `posting_wrong_return_type`,
  `posting_wrong_source_type`, `posting_without_import`,
  `posting_id_not_literal`, `module_extra_hook`, `module_missing_constant`,
  `contract_value_eq`.

## Done when

- Every v1 M3 pass condition holds, proved by a named fixture listed in your
  Result (one table row per pass condition).
- The standard "Done means" in `control/IMPLEMENTER.md` holds.
