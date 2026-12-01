# 038: a third hand-written catalog (JC-012's trigger)

**Hit by:** `examples/payroll`. **Tier: C** (design; see JC-012).

Wanted: reuse a catalog for the `DeductionRule` contract:

```python
catalog = build_catalog([Pension, IncomeTax, Health])   # Catalog[DeductionRule]
```

Wrote instead, in `examples/payroll/deductions.ouro` (lines 14-51, shaped as
JC-012 recommends): `DuplicateRuleId` (3 lines), `DeductionCatalog` (3),
`has_id` (2), `first_duplicate_id` (9), `build_catalog` (6), `rule_ids` (2),
plus the `deduct` engine (2, which is real per-app logic). That is **25
lines of pure boilerplate**, of which only `build_catalog`'s type signature
and the record's field type are specific to the contract. The code was a
copy-paste of `examples/orders/pricing.ouro`; it took a couple of minutes
and nothing went wrong, but it is the third copy (ledger ~40 lines, orders
~40, payroll ~25 after JC-012's shared-ids shape), and `first_duplicate_id`
and `has_id` are now identical in two apps with no module to share them.

So: **costly in lines, not in difficulty.** The trigger in JC-012 ("a
third contract needs a catalog") has been met by `payroll`. Note that
JC-012 sketched `first_duplicate_id` in a platform module; no such module
exists, so each app still copies it.


## Judgment (JC-020)

Decided: do not build. The trigger fired, but a generic `Catalog[C]` needs a contract-typed, field-bounded type parameter (or library-defined declarations), which is Phil's call; examples cannot share code across programs without a stdlib module mechanism. Copies stand; revisit at a fourth catalog or M6. See `docs/judgment-calls.md` JC-020.
