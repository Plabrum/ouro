# Ouro overnight build log

Phil's morning report. Maintained by the controller agent; kept current
throughout the night. Integration branch: `mvp` (never `main`).

_Last updated: 2026-11-30 ~02:24 EST_

## 0. For Phil: start here

**State.** All of tonight's scope is done and green on `mvp`: v0 milestones
1–4 and v1 milestones 2–4, each with grammar, formatter and LSP support,
and every pass condition mapped to a fixture (§1). There are 13 examples, all
running with one command (§2). Every example file shows 0 error cascades
while being typed in Neovim. There is a tested user guide at `docs/guide.md`.
Milestones 5 and 6 were not started.

**Decisions only you can make** (nothing is built for these; the examples
use workarounds):

| What | Where | Recommendation |
|---|---|---|
| Sorting records by a field; a `Map[K, V]` type for grouping and counting. This needs function values. Hit by `report`, `grades`, `todo` and both cold-start tests. | JC-014, **JC-016**, requests 031/033/041 | Two steps: first a scalar `sorted[T: Ord]`, then top-level `def`s usable as `fn(A) -> B` values (no lambdas), giving `sorted(xs, key=f)` |
| A shared generic `Catalog[C]` (3 hand-written catalogs now) | JC-012, **JC-020**, request 038 | Keep the copies until a 4th catalog or M6. If you want it sooner, add an Ouro-written stdlib module first |
| Qualified constructors are noisy when building trees (`Expr.Bin(Op.Add, …)`) | request 022 (evidence against a Decided rule) | Your call; patterns are already unqualified |
| Built-ins can't be shadowed (a local named `sum`) | request 023 (evidence against a Decided rule) | Your call; the message is clear |
| Python habits a new user expects: tuple unpacking in comprehensions, `enumerate`, indexing with a default (3 example hits: `maze`, `todo` ×2), `any`/`all`/`abs`, computed widths in format specs | requests 041, 042, 043; JC-007 | Evidence only. No example needs them |

**Calls made for you overnight** (review, then revert or keep):
`docs/judgment-calls.md` (JC-001 to JC-022, each with options, the
decision and a revisit trigger) and the "Decided overnight" section at the
end of `docs/decisions.md`. Notable additions:
- format specs, including `.Nf` (they match Python exactly);
- `in`/`not in`, `join`, `chars`, `split`, `parse_int`, `strip`;
- `str * int` (it reverses JC-003);
- `checked_mod`/`checked_pow`, `d.weekday`, and two-argument `min`/`max`.

**Known limits** (all are stack exhaustion, an allowed failure):
- a reference cycle through a *generic* type is still dropped recursively;
- deep `==` on recursive values recurses, overflowing at about 4M–8M levels;
- `Q[T | None]` is rejected with an Ouro error rather than flattened.

## 1. Status by milestone

### v0

| Milestone | Pass condition | Status | Proof (fixture / test) |
|---|---|---|---|
| 1 Parse and check | syntax error, unknown name, type mismatch, missing return, shadowed name at right file:line:col | **met** | `fail/syntax_*`, `fail/unknown_name`, `fail/type_mismatch_arg`, `fail/type_mismatch_return`, `fail/missing_return`, `fail/shadowed_{local,param,builtin}` |
| 1 | two unrelated mistakes both reported; syntax error in one fn still checks others | **met** | `fail/two_unrelated_errors`, `fail/syntax_recovery_two_functions`, `fail/syntax_error_then_type_error` |
| 1 | fixtures through real entry point; fail snapshots | **met** | `compiler/tests/fixtures.rs` runs the `ouro` binary; `UPDATE_SNAPSHOTS=1` |
| 2 Editing in Neovim | highlighting, indentation, folding from tree-sitter | **met** | headless `editors/nvim/test/check.lua` via `compiler/tests/editors.rs` (51 capture checks, indent after `:`/`(`/`return`, folds) |
| 2 | diagnostics as you type, same as `ouro check`; half-typed code | **met** | `tests/lsp.rs` (JSON-RPC vs `ouro check`), headless `editors/nvim/test/lsp.lua` via `editors.rs::neovim_lsp_diagnostics_and_format_on_save` |
| 2 | format on save via LSP; `ouro fmt` == LSP output | **met** | `editors/nvim/test/lsp.lua` (`:write` result == `ouro fmt`), `tests/lsp.rs` formatting tests |
| 2 | formatter idempotent, comments stay attached (all fixtures) | **met** | `compiler/tests/fmt.rs` (idempotence, AST equality, comment placement over every fixture; `tests/fmt/*.in/out.ouro`) |
| 2 | parity: every pass fixture parses with tree-sitter, no error nodes | **met** | `compiler/tests/editors.rs`: `every_fixture_parses_with_tree_sitter`, `parity_check_reports_a_broken_file`, `generated_parser_is_up_to_date` |
| 3 Running programs | one documented command builds+runs; rustc failure → ICE | **met** | `README.md` (`cargo run -q -p ouro -- run program.ouro`; `ouro run` once the binary is built, guide §1); `codegen::project::tests::broken_generated_code_is_an_internal_error` |
| 3 | overflow and div-by-zero trap naming Ouro file:line | **met** | `trap/overflow_{add,mul,neg}`, `trap/div_by_zero`, `trap/mod_by_zero`, `trap/pow_negative` |
| 3 | pass fixtures run, stdout snapshots; deep tail recursion | **met** | every `pass/*.stdout`; `pass/tail_loop_deep` (10M iterations), `pass/arith_smoke`, `pass/recursion_fib` |
| 4 Navigating code | hover shows type; go-to-definition | **met** | `tests/lsp.rs::hover_shows_types`, `::definition_jumps_within_the_file`, `::navigation_works_with_a_syntax_error_elsewhere`; Neovim `lsp.lua` steps 4–5 |
| 4 | unused binding / unused function warnings, in check and editor | **met** | `tests/fixtures/warn/{unused_local,unused_in_branch,unused_function}`, `run_prints_warnings_then_runs`, `tests/lsp.rs::warnings_have_warning_severity`, Neovim `lsp.lua` step 6 |

### v1 (milestones 2–4)

| Milestone | Pass condition | Status | Proof |
|---|---|---|---|
| 2 Records & variants | construct/read an `Invoice`, match on lifecycle; approval date only on approved invoices | **met** | `pass/enum_lifecycle`, `pass/records_basic` |
| 2 | record fields can't be reassigned | **met** | `fail/record_field_reassign` |
| 2 | omitted field w/o default, wrong type, different record with identical fields all fail | **met** | `fail/record_missing_field`, `fail/record_wrong_field_type`, `fail/record_nominal_mismatch` |
| 2 | `T \| None` field still needs an argument unless defaulted; explicit `None` valid; `= None` default applies | **met** | `fail/record_optional_field_omitted`, `pass/record_optional_fields` |
| 2 | non-exhaustive match over a closed variant rejected | **met** | `fail/match_missing_case`, `fail/match_guard_not_exhaustive`, `fail/list_pattern_not_exhaustive` |
| 2 | adding a required field identifies constructor sites | **met** | `fail/record_add_required_field` |
| 3 Posting contract & catalog | `InvoiceRecognition` builds with both hooks; missing `entries` / wrong return / wrong source type fail at the declaration | **met** | `pass/posting_basic`, `fail/posting_missing_entries`, `fail/posting_wrong_return_type`, `fail/posting_wrong_source_type` |
| 3 | two rules for `Invoice`, same descriptor type, separate entries; duplicate id → error where the catalog is assembled | **met** | `pass/posting_two_rules`, `pass/catalog_duplicate_id` |
| 3 | enumerate, look up, dispatch | **met** | `pass/posting_two_rules` |
| 3 | two catalogs isolated; importing registers nothing | **met** | `pass/catalog_isolation` |
| 3 | wiring uses the generated descriptor; new rule needs no platform change | **met** | `pass/posting_two_rules`, `pass/catalog_isolation` |
| 4 Ledger demo | approved Feb invoice 10,000 → balanced entries; draft derives none | **met** | `examples/ledger` `expected.stdout` lines 4–15 |
| 4 | close Feb, correct to 12,000 in March → 2,000 adjustment in March linked to Feb; Feb intact | **met** | `examples/ledger` lines 17–30 |
| 4 | re-evaluating corrected invoice → empty diff | **met** | `examples/ledger` lines 32–36 |
| 4 | documented command + automated integration check | **met** | `ouro run examples/ledger/main.ouro` (README); `compiler/tests/examples.rs` |

## 2. Examples

All run through `compiler/tests/examples.rs`: `ouro run` vs
`expected.stdout`, `ouro check` with no warnings, `ouro fmt --check`,
tree-sitter parse with no error nodes.

| Example | State | Notes |
|---|---|---|
| `primes` | **runs** | Format specs (JC-002) and top-level constants (request 003). |
| `collatz` | **runs** | v0 subset. Wanted to return a pair (tuples, v1). |
| `interest` | **runs** | v0 subset. Hand formatting replaced by format specs (204→140 lines); `None` plumbing is 4 lines per checked op (006); `None` conflates "never" and "overflow" (enums, v1). |
| `ledger` | **runs** | 3 modules (platform `ledger.ouro` 331 lines, domain `invoices.ouro`, app `main.ouro`). Output lines 4–15: draft derives nothing, Feb approval posts balanced 10,000; 17–30: Feb closed, 12,000 correction → one 2,000 adjustment dated 2026-03-01 (posted 03-09), linked to inv-1 and its original 02-14 date, Feb entry intact; 32–36: re-evaluation → empty diff; 1–2: duplicate rule id is a typed error at catalog build. Requests 017–019. |
| `calc` | **runs** | Recursive `Expr` enum, `eval -> Result[int, EvalError]` with `except`, `checked_*` overflow, exhaustive `match`, a 100,000-deep `let` chain via tail calls. Trees built in code (no string parsing: JC-010). Requests 020–023. |
| `orders` | **runs** | Order-state enum (Draft → Submitted → Shipped(on) / Cancelled) with `Result` transitions, `OrderId`/`Sku` newtypes (mixing them is a compile error, quoted in the README), `replace`, and a second contract `PricingRule` with three `module ... implements` rules in an app-built catalog (duplicate id is a typed error). Request 024 (catalog boilerplate per contract, JC-012). |
| `report` | **runs** | Parses CSV-like text from a constant with `split`/`parse_int`, reports malformed lines by number, prints per-region and per-product totals as aligned tables. Sorting is a hand-written ordered insert (no `sorted`, JC-014). Requests 030–032. |
| `grades` | **runs** | Gradebook: parses scores from text with `split`/`parse_int`/`Result`, reports malformed lines with a reason, per-student table, class stats, letter histogram, ranking. Ranking is a hand-written insertion sort (JC-016, for Phil). Requests 033–035; now uses `float` averages with `.1f` and `"#" * n` (034), output unchanged. |
| `parse` | **runs** | Calculator over text: 5 modules (`syntax`, `lexer`, `parser`, `evaluator`, `main`); `chars` tokenizer, recursive-descent parser (right-assoc `^`, unary minus), `let` bindings across lines, `error at col N` for every error kind, values as `Result`. Uses `checked_mod`/`checked_pow` (037) and `Token implements Eq` for token tests (JC-019). Requests 036, 037. |
| `payroll` | **runs** | March 2026 payroll, 5 modules: salaried + hourly (overtime), pro-rating by working days from mid-month starts, `Cents` newtype (mixing with `int` is a compile error, quoted in README), a third contract `DeductionRule` (pension, tiered tax, capped health) in an app-owned catalog, skipped employees (late start, nonexistent date). Requests 038–040. |
| `maze` | **runs** | BFS shortest path on 3 mazes (one 61×31, one with no path), path drawn with `*`, cells explored, input validation as `Result` errors. Whole program 0.075 s: immutable lists are fine at this size. Request 042. |
| `todo` | **runs** | Task tracker driven by text commands (add/done/rename/list with filters/undo, plus bad commands), undo via a generic `Stack[T]` of whole previous states, tables ordered by due date with weekday names, overdue summary. 4 modules. Request 043. |
| `life` | **runs** | 20×10 glider + blinker for 8 generations, plus a 100×100 soup for 100 generations in ~0.4 s (list copying isn't a problem). Raised requests 010–016. |

## 3. Language requests

**Process change (at Phil's request, mid-night):** tier-C questions, and any
design question an implementer is blocked on, are no longer parked. A
judgment-call agent reads all the planning docs and decides; each call is
recorded in `docs/judgment-calls.md` (JC-NNN) for Phil's review, and then
built. Tier A/B work is unchanged.

| # | Request | Tier | State |
|---|---|---|---|
| 001 | `int(nan)` traps (not an accepted failure) | C → **JC-001** | decided: keep trap, accepted "for now" failure (docs only) |
| 002 | Small v0 gaps from the red team | B / bug | task 016 |
| 003 | Top-level constants | A | task 013 |
| 004 | `len(str)` (B, task 016); `str * n` | B / C → **JC-003** | `len` **built** (016); no `str * n`, note **built** (017) |
| 005 | f-string format specs | C → **JC-002** | **built** (017): strict Python subset |
| 006 | `except` on `T \| None` | A | task 011 |
| 007 | f-string error cascades to "unknown name" | bug | task 016 |
| 008 | `ouro fmt --help` reads a file named `--help` | bug | task 016 |
| 009 | v0 friction that v1 removes (tuples, enums, records, lists) | A (evidence) | v1 tasks |
| 010 | `x in xs` | C → **JC-004** | **built** (022): `in`/`not in` on lists |
| 011 | joining strings | C → **JC-005** | **built** (022): `join(parts, sep)` |
| 012 | `for` statement for effects | C → **JC-006** | not added; shape agreed for later |
| 013 | misleading error for `in` | bug | **fixed** (022) |
| 014 | default for optional indexing | C → **JC-007** | nothing beyond `except` on optionals (011b) |
| 015 | top-level constants not on branch | resolved | 013a |
| 016 | tree-sitter rejects list patterns | bug | **fixed** (011c) |
| 017 | parenthesized multi-line imports | B | **built** (022) |
| 018 | adjacent string literals concatenate | C → **JC-008** | not added; use `+`; error note **built** (022) |
| 019 | known dates need an `is None` check | C → **JC-009** | not added; `Date.of(...) except:` per date; literal folding agreed as a later step |
| 020 | taking a `str` apart (index, slice, split, parse) | C → **JC-010** | not added now; `chars`/`split`/`parse_int` agreed for the first text-parsing example |
| 021 | `T \| None` → `Result` | C → **JC-011** | not added; `except`; `ok_or` agreed if it recurs |
| 022 | qualified constructors are noisy when building trees | evidence (Decided rule) | **for Phil**: `calc` writes `Expr.Bin(Op.Add, ...)` or wrapper functions; patterns are unqualified |
| 023 | a local can't be named `sum` (built-ins can't be shadowed) | evidence (Decided rule) | **for Phil**: clear message, but bites on natural names |
| 024 | one catalog for every contract | C → **JC-012** | not added; share a `first_duplicate_id(ids)` helper (~40 → ~10 lines per catalog); `Catalog[C]` in Ouro agreed for a third contract |
| 030 | `strip` | C → **JC-013** | added; task 030 |
| 031 | sorting / grouping | C → **JC-014** | not added (no function values / map); `sorted[T: Ord]` agreed for scalars |
| 032 | multi-line string literals | C → **JC-015** | not added; `join([...], "\n")` |
| 033 | ranking records by a field (`grades`, 2nd after `report`) | C → **JC-016** | **for Phil**: fires JC-014 trigger (a), needs function values; recommended: scalar `sorted[T: Ord]`, then top-level `def`s as `fn(A) -> B` values for `sorted(xs, key=...)` |
| 034 | `.Nf` float precision | C → **JC-017** | **built** (034): matches Python's `f"{x:.Nf}"` — `pass/float_precision` (330 values × 8 specs vs python3) |
| 035 | `str * int` | C → **JC-018** (reverses JC-003) | **built** (034) — `pass/str_repeat`, `trap/str_repeat_overflow` |
| 036 | test a value against a variant (`if t is Symbol("+")`) | C → **JC-019** | not added; `implements Eq` + `==` against a constructed variant (`parse` uses it) |
| 037 | `checked_mod`, `checked_pow` | A | **built** (037) — `pass/rt_402_checked_mod_pow_diff` (900 pairs vs a python model), `pass/checked_ops` |
| 038 | third hand-written catalog (JC-012 trigger) | C → **JC-020** | **for Phil**: needs contract-ranging type params (post-v1); copies stand |
| 039 | `Date` weekday | B → **JC-021** | build `d.weekday` (Mon=0) — task 044 |
| 040 | two-argument `min`/`max` | B → **JC-022** | build `min(a, b)`/`max(a, b)` for int/float/str — task 044 |
| 041 | cold-start user evidence (tuple unpacking in comprehensions, dict, sort, `any`/`all`/`abs`) | C (evidence) | **for Phil**; misleading messages fixed in 047 |
| 042 | index with a default; `enumerate` (`maze`) | covered | JC-007 stands (2nd hit, evidence); `enumerate` needs request 041's tuple binding |
| 043 | sort by key; computed format width; weekday-name lookup (`todo`) | evidence | JC-016 (3rd example), JC-002 boundary, JC-007 (3rd hit) |
| 025–029 | editor cascades in mid-file edits (unclosed `(` in a header, half-typed enum payload, orphaned continuation lines, mismatched brackets, type errors next to the syntax error that caused them) | bug | task 025 |

## 4. Red-team findings

| # | Finding | Status |
|---|---|---|
| R1 | Stack exhaustion printed Rust's "has overflowed its stack" text. | **fixed** (009) — `trap/rt_001_stack_overflow` |
| R2 | Out of memory: silent SIGKILL or backend abort text. | **fixed** (009) — `trap/rt_002_out_of_memory` |
| R3 | Deeply nested expressions crashed the compiler / made rustc fail (ICE). | **fixed** (009): nesting limit 200 — `fail/rt_003`, `rt_004`, `rt_006` |
| R4 | `return f(x) if c else y` not compiled as a tail call. | **fixed** (016) — `pass/tail_call_in_conditional_expression` |
| R5 | `int(nan)` traps; NaN isn't an accepted failure. | **tier C**, request 001, waiting for Phil |
| R6 | `007`/`1__0` accepted; `str()` vs f-string mismatch; f-string nested quote message; build-dir name collisions. | **fixed** (016) — `fail/syntax_number_literals`, `pass/str_like_fstrings`, `fail/fstring_nested_same_quote`, `project::tests::similar_names_in_one_directory_never_share_a_build` |

| R7 | Private field reachable through a named record pattern from another file. | **fixed** (023) — `fail/rt_101` |
| R8 | Top-level value cycles through methods/properties/hooks built and overflowed the stack at runtime. | **fixed** (023) — `fail/rt_102`–`rt_104` |
| R9 | Generic `T \| None` at an optional `T` (fields, params, enum payloads, hooks) made rustc reject the generated code (ICE). | **stopgap** (023): rejected with an Ouro error — `fail/rt_107`–`rt_110`, `rt_112`. The docs say these flatten: **fixed properly** (026): they flatten as decisions.md specifies, with one canonical representation so `==` agrees — `pass/rt_107`–`rt_110`, `rt_112`, `pass/generic_empty_vs_found`, `pass/generic_canonical_optional` |
| R10 | An unresolved type parameter leaked into a nested generic call; rustc rejected the result (ICE). | **fixed** (023) — `fail/rt_113` |
| R11 | `replace` on a generic record rejected every valid call. | **fixed** (023) — `pass/rt_111_generic_replace` |
| R12 | Inference order-dependence in a generic field (`known/rt_114`); annotation ignored when arguments fit. | **fixed** (026) — `pass/rt_114`, `pass/generic_annotation_hint` |
| R13 | "can't compare `Point` with `Point`" for two different modules' records. | **fixed** (027): types qualified by module when names collide — `fail/same_name_types/` |
| R14 | Dropping a 30M-node linked list overflows the stack (no recursion in the program). | **fixed** (029) for self-recursive types: iterative drop — `pass/iterative_drop` (10M-node chains, 4 shapes). Mutual recursion **fixed** (031) — `pass/rt_201_mutual_drop`. **Known limits** (stack exhaustion, an allowed failure): a cycle through a *generic* type still drops recursively; deep `==` on recursive values recurses (overflows at 4M–8M levels when the recursive field is a list) |

The v0 red team tried 23 attack families (mangling, escapes, evaluation
order, tail calls, narrowing soundness, i64 boundaries vs Python, ~1700 float
reprs vs Python, 6000 mutated programs); everything else held. Full table in
`control/tasks/009-redteam-v0.md`.

## 5. How to run everything

For users: **`docs/guide.md`** (quick start, a tour for Python programmers,
"what's different from Python", the full built-in reference). Every code
block in it is checked, and every block with an output is run, by
`cargo test -p ouro --test guide`.


From a fresh checkout of `mvp`, with `cargo`, `cc`, the `tree-sitter` CLI
and `nvim` 0.12 installed:

```sh
cargo build --release -p ouro                 # the one binary: target/release/ouro
alias ouro="$PWD/target/release/ouro"

# Every example (each is a directory with main.ouro; the alias works in an
# interactive shell, in a script use the full path instead):
for e in examples/*/; do echo "== $e"; ouro run "$e/main.ouro"; done
ouro run examples/ledger/main.ouro            # the canonical v1 demo

ouro check examples/ledger                    # check a whole project
ouro fmt --check examples                     # formatter, no changes expected
ouro lsp                                      # language server on stdio (used by Neovim)

cargo test                                    # everything below; ~25 s warm; a few minutes from a clean checkout (compiling the workspace)
cargo test --test fixtures                    # pass/fail/trap/warn fixtures via the CLI
cargo test --test examples                    # examples: run vs expected.stdout, no warnings, fmt, tree-sitter
cargo test --test editors                     # tree-sitter parity + corpus, headless Neovim checks
cargo test --test lsp                         # JSON-RPC tests, no-panic prefix sweep
OURO_EXHAUSTIVE_PREFIX=1 cargo test --test lsp no_panic   # the full (slow) sweep
cargo clippy --all-targets -- -D warnings && cargo fmt --check
```

Neovim setup: `editors/nvim/README.md` (build the parser with
`make -C editors/tree-sitter-ouro`, then `require('ouro').setup()`).
Generated programs build into `$OURO_TARGET_DIR` (default
`~/repos/ouro-target`). Exit codes: 1 compile errors, 2 usage, 3 internal
compiler error, 101 runtime error (overflow, division by zero, stack
overflow, out of memory).

## Controller log

- Created `mvp` from `main` (3a69d05), wrote `control/IMPLEMENTER.md`.
- Milestone 1 split into 001 (lexer, resilient parser, diagnostics, CLI,
  fixture harness) and 002 (resolution, type checker, analyses). Single
  implementer on the critical path until `ouro check` works.
- 001 merged (lexer, resilient parser, diagnostics, CLI, harness). 002 merged
  (resolver, bidirectional checker, narrowing, flow analyses). **v0 M1 met.**
  Both implementers fuzzed recovery by deleting every character of every pass
  fixture: no panics; the large majority yield exactly one diagnostic.
- Dispatched 003 (tree-sitter + Neovim) and 004 (codegen + runtime) in parallel.
- Backlog: parser could keep a mistyped `def` header (`ef f(...)`) as a
  `Decl` so callers don't get "unknown name"; repeated uses of one unknown
  name are each reported.
- Decision: a missing `main` is not a `check` error (v1 library modules have
  none); `run`/`build` require it.

- 004 merged (runtime, codegen, `ouro run/build/emit`). **v0 M3 met.**
  Exit codes: 1 compile error, 2 usage, 3 internal compiler error, 101 trap.
- Dispatched 005 (formatter) alongside 003.
- 003 merged (tree-sitter grammar + external scanner, queries, Neovim setup,
  own tree-sitter `indentexpr` since nvim 0.12 has none built in).
- Dispatched 009 (v0 red team) alongside 005.
- 005 merged (formatter). 009's merge broke the build (the formatter tests
  overflow the test-thread stack on 009's deep-nesting fixtures); merge
  reverted locally before pushing, sent back to impl-009 to fix.
- A red-team test program was left spinning at 100% CPU for hours; killed.
  Added time-limit, memory-cap and `CARGO_BUILD_JOBS=2` rules to
  `control/IMPLEMENTER.md` after a low-memory event.
- Dispatched 006 (language server).
- 009 merged after its fix: every compiler entry point runs on its own
  256 MiB stack; compiler panics print only an Ouro ICE message (exit 3).
- Dispatched 008 (v0 example programs + examples harness).
- 006 merged (`ouro lsp`: hand-rolled JSON-RPC, diagnostics, formatting;
  Neovim format-on-save). **v0 M2 met.** Dispatched 007.
- 007 merged (hover, go-to-definition, unused warnings). **All of v0 (M1–M4) met.**
- Dispatched 010 (records, newtypes, aliases), start of v1.
- 016 merged (9 fixes: R4, R6, `len(str)`, `--help`, long diagnostic lines). Dispatched 017 (format specs, JC-002).
- 017 merged (format specs; `primes` 99→75 lines, `interest` 204→140, output identical). Dispatched 012 (lists, tuples) in parallel with 010; list/tuple patterns moved to 011.
- 010 finished but used ~357k tokens; impl-012 (Opus) hit the 5-hour usage
  limit mid-task with uncommitted work. **At Phil's request, implementers now
  run on Sonnet** (`claude --model sonnet`), and big tasks are split: 011 →
  011a/b/c, 013 → 013a/b, 014 → 014a/b (compiler vs editor layers), with
  context-economy rules in `IMPLEMENTER.md`.
- 010's branch conflicts with 016/017 on `mvp`: 010b (Sonnet) is merging.
  012's WIP committed; 012b (Sonnet) is finishing it.
- 010 merged (records, newtypes, aliases, full stack; 010b resolved the
  conflicts). Dispatched 011a (enums/match compiler, Sonnet).
- 012 merged (lists, tuples, comprehensions, `range`, `len`/`sum`/`max`/`min`; full stack). Dispatched 013a (modules/Date compiler).
- 011a merged (enums, `match`, all pattern forms, Maranget exhaustiveness). 013a done, merging 011a. Dispatched 019 (`life` example).
- 013a merged (modules, imports, `private`, top-level values, `Date`; `primes` uses constants now). Dispatched 011b (generics, `Result`, `except`).
- 019 merged (`life`). Judge (Sonnet) decided JC-004..007. Dispatched 021 (test speed).
- 011b merged (generics, prelude `Result` written in Ouro, `except` on `Result`/`T | None`; `interest` uses `except`). **v1 M2 compiler complete**; editor layers 011c/013b pending. Dispatched 014a (contracts, `posting`, catalogs).
- 021 merged: whole `cargo test` ~113 s → ~11 s (sampled, parallel LSP prefix sweep; `OURO_EXHAUSTIVE_PREFIX=1` for the full one). Dispatched 011c (editor layers for enums/match/generics/except).
- 014a merged (contracts, `module ... implements`, `posting`, `X.descriptor`, catalogs as ordinary Ouro code). **v1 M3 met in the compiler**; editor layers 014b pending. Dispatched 015 (`ledger`).
- 011c merged (editor layers for enums/match/generics/except; request 016
  fixed; every fixture/example except contract ones in the parity sweeps).
- 015 finished: `examples/ledger` meets every v1 M4 condition (see §2).
  Its merge conflicts only in the tests' pending-grammar lists, so 014b
  (contract/posting editor layers, Sonnet) starts from the ledger branch and
  lands both. Dispatched 018 (`calc`).
- Judgment-call agent decided JC-001..003 (`docs/judgment-calls.md`); task 017 drafted.
- 008 merged (3 v0 examples + harness, 7 requests). Dispatched 016
  (red-team/examples cleanup).
- **~05:52: usage limit reached** (resets 07:40). Stopped dispatching. `mvp`
  is green (cargo test, clippy -D warnings, fmt --check) and pushed at v0 M1.
  impl-003 (tree-sitter, worktree `../ouro-wt/003-tree-sitter`) and impl-004
  (codegen, `../ouro-wt/004-codegen`) were mid-task. Their tabs say they
  resume automatically at 07:40. They only commit to their own branches;
  nothing is merged until it has been reviewed.
- Next when resumed: review/merge 003 and 004, then 005 fmt + 006 lsp,
  007 navigation, 008 v0 examples (tasks already drafted in
  `control/tasks/`), then plan v1 M2–M4 slices (records/newtype/alias;
  enums/match/Result/except/generics; lists/tuples/comprehensions;
  modules/imports/Date; contracts/posting/catalog; ledger example).

- (resumed) 018 merged (`calc`). Judge decided JC-010, JC-011 (both "not now"). Dispatched 020 (`orders`).
- 014b + ledger merged: editor layers for contracts / `module ... implements` / `posting`; no pending-grammar exclusions remain (every fixture and example is in the tree-sitter, formatter and Neovim sweeps). **v1 M2, M3 and M4 met.**
- Judge decided JC-012 (catalogs per contract stay ordinary code). Dispatched 013b (module editor layers, LSP whole-project analysis).
- 020 merged (`orders`). **All seven examples run.**
- 013b merged (LSP analyses the whole project with unsaved buffers; cross-file hover/go-to-definition; headless Neovim test on `examples/ledger`). Dispatched 022 and 023 (red team v1).
- 022 merged (`in`, `join`, parenthesized imports; `life` and `ledger` use them). Dispatched 024 (editor dogfooding).
- 024 merged: every example file is typed into headless Neovim (44 states
  each). Typing front to back is clean everywhere; every file ends with zero
  diagnostics, correct hover, cross-module go-to-definition, and is unchanged
  by format-on-save. Mid-file edits show cascades (max 8 diagnostics in one
  state, `calc`); budgets locked in a test. Dispatched 025 (fix them).
- 023 merged (v1 red team: 22 attack families incl. 40 random programs vs
  `python3`, 201 format specs vs Python, `Date.of` vs `datetime.date`;
  7 holes fixed, see §4). 025 merged: **0 cascades in every example**
  (e.g. `calc` max diagnostics per state 8 → 2). One snapshot (`rt_113`)
  updated on merge: 025's suppression removed a downstream error.
- Dispatched 026 (optional flattening through generics, per decisions.md;
  inference fixes) and 027 (diagnostic review).
- 027 merged: every fail/warn/trap snapshot reviewed (most already fine);
  3 spans narrowed, same-named types qualified by module, one build-tool
  mention removed, generated programs get a panic hook (an unexpected panic
  prints an Ouro runtime error, never Rust's text).
- Dispatched 028 (`examples/report`, a text-processing program, which is
  JC-010's revisit trigger: builds the agreed `chars`/`split`/`parse_int`).
- 026 merged (optional flattening through generics; first review sent back: equal values could compare unequal; fixed with a canonical representation). Dispatched 029 (iterative drop).
- 028 merged (`report` example; `chars`/`split`/`parse_int`; a merge conflict with 026 was resolved by 028b). Judge decided JC-013..015. Dispatched 030 (`strip`, report follow-ups, report's cascades).
- 029 merged (iterative drop). Dispatched 031 (final red-team round).
- 030 merged (`strip`; `report` accepts padded fields, data via `join`; report's editor cascades 9 → 0, so every example is at 0).
- *(Earlier, now resolved:)* a second usage-limit pause stopped dispatching
  with 014b and 018 in flight; everything it listed as remaining has since
  merged.
- 031 merged (final red team): mutually recursive types (A holds B holds A)
  are now freed iteratively through a shared worklist — `pass/rt_201_mutual_drop`
  (6M-node 3-way cycle through a list). Held attacks became
  `pass/rt_202_text_edges` (~700 text-builtin cases vs Python) and
  `pass/rt_203_optional_flattening`; 139 random programs matched python3.
  Disk freed by Phil (now 121 GB free).
- 032 merged (`examples/grades`, 9th example; requests 033–035). Judge
  decided JC-016 (ranking: **Phil's call**), JC-017 (`.Nf`: build), JC-018
  (`str * int`: build). Dispatched 034 (both, plus `grades` rewrite).
- 033 merged (no holes): `strip` matched Python on ~900 inputs
  (`pass/rt_301_strip_edges`); cross-module go-to-definition, hover and
  break/fix diagnostics on `orders` and `ledger` all correct — 4 new tests in
  `compiler/tests/lsp.rs`.
- Usage limit hit (all agents); resumed at the 3:20 UTC reset, implementers
  nudged.
- 034 merged (`.Nf` and `str * int`; `grades` drops its three workarounds).
- 036 merged (diagnostic review round 2: 29 snapshots + 10 broken `grades`
  variants; `str * str` wording, notes on int-only specs).
- 035 merged (`examples/parse`, 10th example). Request 036 split: variant
  test → judge (**JC-019**: not added, use `Eq` + `==`); `checked_mod` /
  `checked_pow` → tier A (037).
- 037 merged: `checked_mod`/`checked_pow`; forgetting `except:` is now one
  error naming the binding (was four) — `fail/missing_except_parse_int`;
  `f"{x=}"` gets its own message; `parse` uses `Token ==`. It exposed an
  existing editor cascade (half-typed `case Ctor(` loses its bindings), so
  `parse`'s dogfood budgets are temporarily above 0 → task 038.
- 039 merged (red team, no holes): `.Nf` byte-identical to python3 over
  ~1,700 values × 11 specs incl. subnormals and near-ties (`rt_401`);
  `checked_mod`/`checked_pow` vs a python model (`rt_402`); `str * int`
  edges, out-of-memory only under a cap (`rt_403`); the one-error
  suppression can never let a program build (`fail/rt_404`). It also
  caught that 037's claimed `pass/checked_mod_pow` was never committed;
  `rt_402` covers it, and IMPLEMENTER.md now requires a clean `git status`
  before DONE.
- 038 merged: a damaged `case` pattern or `if` header no longer cascades
  into "unknown name" errors (one syntax error only; 6 `fail/cascade_case_*`
  / `cascade_header_if_cut` fixtures); a header line inside an unclosed
  bracket ends it. **All 19 example files are back at 0 cascades.**
- 040 merged (`examples/payroll`, 11th example; its budgets dropped to 0
  cascades with 038 in — **all 24 example files at 0**). Requests 038–040 →
  judge: JC-020 (shared catalog: **Phil's call**), JC-021 (`d.weekday`:
  build), JC-022 (`min(a, b)`/`max(a, b)`: build) → task 044.
- 041 merged (cold-start user test: a fresh agent wrote 3 programs from
  the docs only). The bank program compiled first try; frictions: Python
  habits get unhelpful errors (`s.split`, `{}`, `for`), no user guide or
  built-in list, identical per-command `--help`. → 042 (messages, decided
  overnight) and 043 (`docs/guide.md`, tested).
- 042 merged: Python habits now get the Ouro way in the error (`s.split` →
  `split(s, sep)`, `{}` → "no dict or set literals", `for` mentions
  comprehensions, `key=len` leads with "functions can't be used as values
  yet"); per-command `--help`. Dispatched 044 (`weekday`, `min`/`max`).
- 043 merged: `docs/guide.md`, the user guide (890 lines); `compiler/tests/guide.rs`
  checks every `ouro` block, runs every block with an output, and fails if a
  built-in is missing from the reference. JC-003 marked superseded by JC-018.
- 044 merged: `d.weekday` (Monday = 0; 260 dates vs python, years 1–9999)
  and two-argument `min`/`max` (NaN as Python); `payroll` drops its
  hand-written `weekday` and three caps; guide updated. Dispatched 045
  (cold-start round 2, with the guide) and 046 (hover for built-ins and
  `Date` fields, which showed nothing).
- 045 merged (cold-start round 2, with the guide): **4 errors across 3
  programs (one a typo), no design docs needed, no type errors** — vs about
  10 errors and 10 docs gaps in 041. Remaining frictions → request 041
  (evidence for Phil) and task 047 (two messages + six guide gaps).
- 047 merged: `except` anywhere but after a binding says so (was "expected
  the end of the line"); tuple-in-comprehension note shows the helper
  shape; guide gains top-level constants, search/filter idioms without
  `for`, `except` placement, string alignment.
- 046 merged: hover on every built-in (all forms of `min`/`max`/`range`)
  and on `Date` fields; a test fails if a built-in lacks hover text.
- 048 merged (tooling consistency, no bugs): fmt stable and meaning-preserving
  on guide blocks; tree-sitter parses every accepted file cleanly and is
  knowingly lenient on 28 syntax-error fixtures (exact allowlist, reasons
  documented); LSP survives every example truncated at every line.
- 049 merged (`examples/maze`, 12th example). Full suite now ~55 s.
- 051 merged: your own functions used as values get the same headline as
  built-ins; `max/min(..., key=)` gets a note on what to do instead; guide
  documents `pass`.
- 050 merged (final differential red team, no holes): 640 random programs
  over 11 feature areas byte-identical to python3, 12 trap paths exact;
  generator in `tests/redteam/`, sample `pass/rt_501_differential_sample`.
- 053 merged: cross-module definition/hover/break-fix checks on `parse`
  and `payroll` (14 checks, no bugs; 4 tests).
- 052 merged (fresh-clone audit): from a clean clone every §5 and guide
  quick-start command works as written; every §1 pass-condition row's
  fixture exists, passes and tests its claim; all 12 examples run; §0
  counts verified. 6 small log corrections. Suite ~77 s idle, 47 s of it
  `tests/lsp.rs` → task 054.
- 054 merged: `tests/lsp.rs` 47.7 s → 6 s (the any-prefix sweep is chunked
  across workers; dev profile `opt-level = 1`; same cuts and assertions).
  Whole suite ~25 s warm.
- 055 merged (`examples/todo`, 13th example). Request 043 triaged as
  evidence for JC-016 / JC-007.
