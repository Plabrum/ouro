# 015: `examples/ledger`: the v1 milestone 4 demo

The canonical Ouro app. Get it **exactly** right against `docs/v1.md` §4 and
`docs/design.md` (Python Ledger Example). Write it as a real user would,
starting from the problem. Every language feature it needs should already
exist (records, enums, `Result`, lists, modules, `Date`, contracts,
`posting`, catalogs). Read `docs/v1.md` §3–4, `docs/design.md`, and
`docs/decisions.md` (State; The `posting` form).

## Build

`examples/ledger/` as a multi-module project:
- `ledger.ouro` (or `ledger/` package): the platform. `Entry`,
  `PostedEntry` (entry + rule id + source lookup key + accounting
  effective date + posting date), `Ledger` (a record holding
  `list[PostedEntry]`), the `PostingRule[Source]` contract,
  `PostingDescriptor`, `PostingCatalog` (built via a function returning
  `Result[PostingCatalog[S], DuplicateRuleId]`; lookup, iteration,
  dispatch), `posting` (whatever the compiler's `posting` form expects to
  import), engine-owned `diff` (ordinary function, not overridable), commit
  (returns a new `Ledger`), and a **closed-period policy**: entries whose
  effective date falls in a closed period are posted as adjustments dated
  in the first open period, linked to the original effective date. Validate
  rule output (balanced debit/credit, positive cents).
- `invoices.ouro`: the domain: `InvoiceId` newtype, `Line`, `Invoice`,
  `InvoiceState` (`Draft` / `Approved(on: Date)`), `Account` enum, and the
  `InvoiceRecognition` posting rule (and a second rule, e.g. `InvoiceTax`,
  if needed to show two rules in one catalog).
- `main.ouro`: the app. Builds its catalog explicitly, then runs the
  scenario, printing a clear human-readable trace:
  1. Draft February invoice for 10,000 cents → rule derives no entries.
  2. Approve it in February → balanced 10,000 debit/credit posted.
  3. Close February.
  4. Correct the invoice to 12,000 cents in March → the rule derives the
     complete 12,000 posting; the platform computes a **2,000** balanced
     adjustment, appended in March, linked to the February invoice and its
     original effective date. February entries remain intact (print them).
  5. Evaluate the same corrected invoice again → empty diff.
  6. Print final balances per account.
  Print enough that a reader can verify each v1 M4 pass condition from the
  output alone.
- `expected.stdout`, `README.md` (what it does, the one command to run it,
  which language parts it exercises, what was awkward).
- The examples harness already runs it (`ouro run`, `fmt --check`, no
  warnings, tree-sitter parity).

## Language requests

Whenever Ouro can't do something you naturally wanted, or makes it awkward,
file `control/requests/NNN-slug.md` (next free number) with: the code you
wanted to write, what you wrote instead, and a suggested tier (A: already in
the docs; B: small, unspecified, one obvious answer; C: changes direction),
then work around it. Also file compiler bugs as tier "bug" with a minimal
repro. Don't change the compiler yourself in this task.

## Done when

- `cargo test` runs the ledger example and it passes.
- Your Result maps each v1 M4 pass condition to the lines of
  `expected.stdout` that demonstrate it.
- The standard "Done means" in `control/IMPLEMENTER.md` holds.

## Note from the controller

Everything the ledger needs is on `mvp`. Start by reading the multi-file
fixtures `tests/fixtures/pass/posting_basic/`, `posting_two_rules/`,
`catalog_isolation/` and `catalog_duplicate_id/` to see how the `posting`
form, descriptors and catalogs work today, and the Result sections of
`control/tasks/014a.md`, `011b-enums.md` and `013a.md`. Then write the real
app; don't copy the fixtures' platform code blindly. If you hit a design
question, write it under `## Blocked` and stop.

## Result

Added `examples/ledger/` (`ledger.ouro` platform, `invoices.ouro` domain,
`main.ouro` app, `expected.stdout`, `README.md`). Run:
`ouro run examples/ledger/main.ouro`. `cargo test` runs it through the
examples harness (run, check with no warnings, `fmt --check`); clippy and
`cargo fmt --check` are clean.

### v1 M4 pass conditions → `expected.stdout` lines

- Approved February invoice, 10,000 balanced; draft derives nothing: lines
  5 (draft derives 0 entries), 13 (10,000 posted), 15 (debits 10,000 =
  credits 10,000).
- Close February, correct to 12,000 in March: line 20 (rule derives the full
  12,000), 21 (engine diff: one 2,000 adjustment), 26-28 (2,000 entry
  dated 2026-03-01, posted 2026-03-09, same rule and invoice key, original
  effective date 2026-02-14), 24-25 and 29 (February entry intact), 30
  (balanced at 12,000).
- Re-evaluating gives an empty diff, effective lookup includes the
  adjustment: lines 33 (diff: 0 entries) and 35-36 (nothing added).
- Final balances: 39-40. Local run command and the automated check: README
  and the examples test.
- Catalog built explicitly, duplicate id detected at build: lines 1-2.

### Judgment calls

- `Account` is in `ledger.ouro`, not `invoices.ouro`: `Entry` needs it and
  the domain imports the platform (a cycle otherwise).
- One rule only (`InvoiceRecognition`): a second rule would add a second
  adjustment and blur the single 2,000-cent one.
- Closed periods are a single `closed_before` date. The adjustment lands on
  that date; its `PostedEntry.entry` keeps the original effective date, which
  is the link and what the diff compares against.
- Rule output is validated (positive cents, different accounts); each entry
  is one debit/credit pair, so valid entries are balanced.
- Requests filed: 017 (parenthesized imports), 018 (adjacent string
  literals), 019 (known dates need an `is None` check). 012 (no `for`) and
  011 (`join`, not on this branch) also bit; I wrote `join_with`.
- Tree-sitter parity: the grammar doesn't know `contract`/`newtype`/enums/
  `posting`, so I excluded `examples/ledger` from the parity checks in
  `compiler/tests/editors.rs` and `examples.rs`, as was done for `interest`.

## Notes for controller

- Remove the `examples/ledger` parity exclusions (two small filters in
  `compiler/tests/editors.rs` and `examples.rs`) once the grammar covers v1
  syntax.
