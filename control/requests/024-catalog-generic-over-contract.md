# 024: a catalog can't be written once for every contract

**Hit by:** `examples/orders` (and `examples/ledger`). **Tier: C.**

Wanted: one reusable catalog for any contract, so the second contract doesn't
re-implement the same duplicate-id logic:

```python
record Catalog[C: Contract with id]:
    private rules: list[C]

def build_catalog[C](rules: list[C]) -> Result[Catalog[C], DuplicateRuleId]: ...
```

Wrote instead: `PricingCatalog`, `DuplicateRuleId`, `has_id`, `first_duplicate`,
`build_catalog` and `rule_ids` in `examples/orders/pricing.ouro`, a near copy
of the ledger's `PostingCatalog` code. A contract can't be a type parameter,
and there is no way to say "any contract with a required `id: str`", so the
`id` access and the duplicate check can't be shared. Fine for two contracts;
every new contract pays about 40 lines of identical boilerplate.

Tier C because it needs a way to abstract over contracts (or a stdlib
`Catalog` type known to the compiler), which is a design decision.

## Decided: JC-012

Not added (`docs/judgment-calls.md` JC-012). Share a `first_duplicate_id(ids: list[str]) -> str | None` helper per app; a `Catalog[C]` written in Ouro is the agreed shape once a third contract needs a catalog.
