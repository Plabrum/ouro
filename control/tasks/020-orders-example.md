# 020: `examples/orders`: an order workflow with a second contract

Write it **as a real user would**, starting from the problem. Read
`docs/design.md`, `docs/decisions.md` (Contracts; The posting form) first.

## The program

`examples/orders/` (multi-module):
- An order-state **enum**: `Draft` → `Submitted` → `Shipped` / `Cancelled`,
  with payloads where they carry data (e.g. `Shipped(on: Date)`).
- **Newtypes** `OrderId` and `Sku` that must never mix (show in the README
  the compile error you get if you try; don't commit a failing program).
- **Records** updated with `replace` as the order moves through states;
  transitions return `Result[Order, TransitionError]` (e.g. can't ship a
  cancelled order).
- A **second contract**, unrelated to postings: pricing rules
  (`contract PricingRule` with e.g. `id`, `applies(order) -> bool`,
  `adjust(order, subtotal) -> int`), several `module ... implements
  PricingRule` rules (bulk discount, coupon, shipping fee), and an
  **app-owned catalog** of them built explicitly in `main`, with duplicate
  ids a typed error. It must prove contracts are general, not specific to
  postings. If the catalog type has to be hand-written for this contract
  (the ledger's catalog is ordinary Ouro code too), write it.
- Print a trace of a few orders through the workflow with prices.

## Language requests

Whenever Ouro can't do something you naturally wanted, or makes it awkward,
file `control/requests/NNN-slug.md` (next free number) with: the code you
wanted to write, what you wrote instead, which example hit it, and a
suggested tier (A: already in the docs; B: small, unspecified, one obvious
answer; C: changes direction). Then work around it. Also file compiler bugs
(wrong output, bad or cascading diagnostics, crashes, bad editor behaviour)
as tier "bug" with a minimal repro. Do **not** change the compiler yourself.

## Done when

- `cargo test` runs the example through the examples harness and it passes
  (`ouro run` output, no warnings, `fmt --check`, tree-sitter parity).
- `README.md`: what it does, the one command to run it, which language parts
  it exercises, and what was awkward (honestly).
- `expected.stdout` verified independently (e.g. an uncommitted Python
  script); say how in your Result.
- Requests filed for every awkward spot and bug.
- The standard "Done means" in `control/IMPLEMENTER.md` holds.

## Note from the controller

Contracts and `module ... implements` work in the compiler (see
`tests/fixtures/pass/contract_basic.ouro` and the Result of
`control/tasks/014a.md`). Their tree-sitter/formatter support (task 014b) is
landing in parallel, so the examples harness's tree-sitter check may fail on
your example until then. If it does, temporarily add `examples/orders/` to
the same pending-grammar exclusion the harness uses for contract syntax and
say so in your Result; before finishing, `git merge mvp` and remove the
exclusion if 014b has landed. Request numbers 017–023 are taken; start at
the next free number after checking `control/requests/` on `mvp`
(`git show mvp:control/requests` and the ledger branch's 017–019).

## Result

Added `examples/orders/` (`model.ouro`, `pricing.ouro`, `rules.ouro`,
`main.ouro`, `README.md`, `expected.stdout`): an order state machine (enum
with payloads, `OrderId`/`Sku` newtypes, `replace`, `Result` transitions) and
a second contract, `PricingRule`, with three `module ... implements` rules
and an app-built catalog in `main` (duplicate ids are a typed
`DuplicateRuleId`). Run: `ouro run examples/orders/main.ouro`. The newtype
mixing compile error is quoted in the README.

- `expected.stdout` verified by an uncommitted Python script that recomputes
  the prices and trace independently; `diff` was clean.
- Tree-sitter: 014b has not landed on `mvp` (checked `git log mvp`), so
  contract syntax fails the grammar. I excluded `examples/orders` from both
  tree-sitter checks (`PENDING_014B` in `compiler/tests/examples.rs` and a
  `retain` in `compiler/tests/editors.rs`). Remove both once 014b lands.
- Request filed: `024-catalog-generic-over-contract` (tier C). Other awkward
  spots are existing requests 011, 012, 019, 022, cited in the README.
- `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt
  --check` are clean.
- Judgment call: the contract is non-generic (`PricingRule`, not
  `PricingRule[T]`), since it only ever prices an `Order`.
- 014b landed: merged `mvp`, removed both temporary tree-sitter exclusions,
  reformatted `main.ouro` and `pricing.ouro` with the new formatter
  (`expected.stdout` unchanged); tree-sitter parity and `fmt --check` pass.
