# 025: Fix the editor cascades found by dogfooding (requests 025–029)

Task 024 typed every example through headless Neovim and found cascades in
mid-file edit states. Read `control/tasks/024-editor-dogfood.md` (Result)
and requests `control/requests/025`–`029`; each has a minimal repro.

## Do

For each request, in order of how many diagnostics it causes: make the
mistake produce **one** diagnostic at the real mistake (plus nothing
downstream), by improving parser recovery or by suppressing semantic errors
that are caused by a syntax error (the anti-cascade rules already described
in `control/tasks/002-checker.md`'s Result: error nodes have unknown type,
and checks that depend on recovered structure are skipped). Each fix gets a
`fail/` fixture with exactly one diagnostic (the request's repro), and must
not change any existing snapshot except to remove cascade diagnostics.

Then lower the per-example budgets in
`editors/nvim/test/dogfood_budget.json` to the new measured numbers, so the
improvement is locked in. Report before/after per example in your Result.

If a request turns out to need a language decision, leave it, and say so.

## Done when

Requests 025–029 fixed (or explained), budgets lowered, the standard
"Done means" holds.

## Result

**What changed** (all cascades from requests 025–029 are gone; every example now
has 0 cascades in all 44 states).

- 025 (lexer): after an unclosed bracket is abandoned at a statement keyword,
  lines it swallowed no longer produce a "indentation doesn't match" error.
- 028 (lexer): a closer that matches an *outer* bracket reports the inner
  unclosed one once and drops the rest; an unterminated string inside a bracket
  suppresses the separate "never closed" for it.
- 027 (parser): after "unexpected indentation" the orphaned block's own
  errors are dropped; no second error if the line above already failed; a
  stray closer after the orphan tail isn't reported; bare `match` followed by an
  indented block says "expected an expression after `match`".
- 026: `Variant.broken` / `VariantInfo.broken`: a variant whose payload failed to
  parse isn't checked at construction or in patterns (pattern names still bind,
  with unknown type).
- 029: a header missing its `:` (`if`/`case`/`match`) has its condition,
  lone-name pattern or subject turned into an error node (no "unknown name"/"no
  case"); a half-typed name before orphaned lines is forgotten the same way;
  "can't tell what type" is skipped when an argument was of unknown type;
  arguments to calls of a def that failed to parse are not asked for a type
  (`[]`); a `name = <error>` in a module/contract body no longer reads the
  next line as a second error (that also fixed the spurious "missing hook").
- General: the lexer now reports *ranges* left in doubt by an unclosed bracket
  (`LexOutput::unclosed`); parser errors inside them are suppressed, and a
  parameter read from the next line inside one isn't a parameter.
- Fixtures `tests/fixtures/fail/cascade_*.ouro` (8), each exactly one
  diagnostic. No existing snapshot changed.
- `editors/nvim/test/dogfood_budget.json` lowered to the measured numbers.

**Before/after** (cascades; max diagnostics in one state)

| file | cascades | max diag |
|---|---|---|
| calc/main | 8 → 0 | 8 → 2 |
| collatz/main | 3 → 0 | 2 → 2 |
| interest/main | 4 → 0 | 3 → 3 |
| ledger/invoices | 7 → 0 | 4 → 2 |
| ledger/ledger | 12 → 0 | 6 → 2 |
| ledger/main | 6 → 0 | 7 → 7 |
| life/main | 8 → 0 | 6 → 2 |
| orders/main | 2 → 0 | 5 → 5 |
| orders/model | 8 → 0 | 5 → 2 |
| orders/pricing | 11 → 0 | 7 → 2 |
| orders/rules | 3 → 0 | 3 → 2 |
| primes/main | 4 → 0 | 2 → 2 |

(The remaining max-diagnostic numbers of 3, 5, 7 are prefix states with several
honest "unfinished construct" errors, which the cascade definition excludes.)

**See it**: `cargo test --test editors typing`, or the verbose nvim command in
task 024's Result.

**Judgment calls**

- Over-indented but otherwise fine lines are still kept (the existing unit test);
  they're dropped only when the line above is a lone name, a bare `return`, or
  already an error, or when the block itself has syntax errors.
- A lone capitalized `case` pattern without `:` is replaced by an error pattern;
  other patterns keep their bindings (replacing them caused "unknown name"s).
- Errors inside an unclosed-bracket range are all suppressed; a real second
  mistake in that range appears once the bracket is fixed.
- No language decisions needed.
