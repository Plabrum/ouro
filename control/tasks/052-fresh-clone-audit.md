# 052: Fresh-clone audit of the morning report

Read `control/IMPLEMENTER.md`. Phil will read `docs/build-log.md` first
thing. Verify it is **true**, starting from nothing.

1. `git clone ~/repos/ouro /tmp/claude-…/scratchpad`-style path is not
   available to you; use `~/repos/ouro-wt/052-fresh-clone-audit/clone`
   (`git clone --branch mvp ~/repos/ouro clone`, not committed; add it to
   nothing). In the clone, follow **build-log §5** and **guide §1 (Quick
   start)** exactly as written, command by command. Every command that
   fails, prints something other than what the doc says, or needs an
   unstated step is a finding.
2. For every row of the §1 pass-condition tables (v0 and v1): run the
   named fixture or test in the clone, and check that it exists and
   passes and that it actually tests what the row claims (read it).
   Verdict per row: ok / wrong fixture / weak / missing.
3. For every row of the §2 examples table: `ouro run` it in the clone, and
   check the README's run command and that the row's claims match the
   example (spot-check one claim each).
4. Check every count in §0 ("12 examples", "0 error cascades", JC range,
   …) against reality.

Fix **only** `docs/build-log.md`, the guide's quick start and example
READMEs where they're wrong (don't touch compiler code; list compiler or
test problems under Notes for controller). Put the full row-by-row table
in your Result.

Respect the machine limits; use the shared `~/repos/ouro-target` for the
clone's builds (`OURO_TARGET_DIR`, `CARGO_TARGET_DIR`) so you don't fill
the disk. Delete the clone before finishing. Before `IMPLEMENTER DONE`:
`git status` clean, every file in your Result committed.

Done when the tables are in your Result.

## Result

Audited a fresh `git clone --branch mvp` at eb2b409 (rustc/cargo, cc,
tree-sitter CLI and nvim 0.12 present on this machine).

**Changed:** only `docs/build-log.md` (6 small corrections, listed at the end).
No guide or example README needed changes.

### Step 1: build-log §5 and guide §1, run command by command

| Command | Result |
|---|---|
| `cargo build --release -p ouro` (also plain `cargo build --release`) | ok, 23 s cold; binary at `target/release/ouro` |
| loop `ouro run` over `examples/*/` | ok: all 12 exit 0, stdout identical to `expected.stdout` (path is `examples/x//main.ouro`, works) |
| `ouro run examples/ledger/main.ouro`, `ouro check examples/ledger`, `ouro fmt --check examples` | ok (silent, exit 0) |
| `ouro lsp` | starts; exits 1 on immediate EOF (expected) |
| `cargo test` | ok, all green. **~1 m 50 s from clean**, ~1.5 min of test binaries warm. Doc said "~15 s warm": **fixed** |
| `cargo test --test fixtures/examples/editors/lsp`, `OURO_EXHAUSTIVE_PREFIX=1 cargo test --test lsp no_panic` (118 s), clippy `-D warnings`, `cargo fmt --check` | ok |
| `make -C editors/tree-sitter-ouro` | ok (parser.c is committed; CC only) |
| guide §1: `ouro run/check/build -o/fmt/fmt --check/--help`, `hello.ouro` output, exit codes 0/1/2 (nonexistent file → 2) | all as written |
| README `cargo run -q -p ouro -- run …` | as written |

Unstated steps: none blocking. Nits: `alias` in the §5 block doesn't expand
in a script (noted in the doc); example READMEs say bare `ouro run`, relying
on the binary being on `PATH` (guide §1 says how).

### Step 2: §1 pass-condition tables (fixture exists, passes, tests the claim)

All named fixtures exist (multi-file ones, e.g. `posting_*`, are directories)
and pass in `cargo test`. Verdicts after reading each:

| Row | Verdict | Notes |
|---|---|---|
| v0 M1 errors at file:line:col | ok | `unknown_name`, `type_mismatch_{arg,return}`, `missing_return`, `shadowed_{local,param,builtin}`, `syntax_*` each give the one expected error; snapshots carry `file:line:col` |
| M1 two mistakes; recovery | ok | `two_unrelated_errors` (2 errors, 2 fns), `syntax_recovery_two_functions` (2 syntax errors), `syntax_error_then_type_error` |
| M1 real entry point, snapshots | ok | `fixtures.rs` uses `CARGO_BIN_EXE_ouro`; `UPDATE_SNAPSHOTS` |
| M2 highlight/indent/fold | ok | `check.lua`; the doc said "18 capture checks", actual **51**: **fixed** |
| M2 live diagnostics = `ouro check`; half-typed | ok | `lsp.rs`, `lsp.lua` steps 2–3; test name `neovim_lsp` in doc was wrong (real: `neovim_lsp_diagnostics_and_format_on_save`): **fixed** |
| M2 format on save | ok | `lsp.lua` step 7, `lsp.rs` formatting asserts `newText == ouro fmt` output and no edits for a broken file |
| M2 formatter idempotent, comments | ok | `fmt.rs::formatting_is_stable_and_preserves_code_and_comments` over fixtures, examples, `tests/fmt` |
| M2 parity | ok | test `parity` doesn't exist; real `every_fixture_parses_with_tree_sitter`: **fixed** |
| M3 one command; ICE | ok | README documents `cargo run -q -p ouro -- run`, not literally `ouro run file.ouro`: **reworded**. ICE unit test asserts no rustc text leaks |
| M3 traps name file:line | ok | all six `trap/*` print `runtime error: … at file:L:C` |
| M3 stdout snapshots; deep tail recursion | ok | `tail_loop_deep` is 10M iterations (twice) plus swap/keyword cases |
| M4 hover, definition | ok | assertions check the exact hover text and positions |
| M4 unused warnings | ok | 3 `warn/` fixtures, `run_prints_warnings_then_runs`, `warnings_have_warning_severity`, `lsp.lua` step 6 |
| v1 M2 construct/match lifecycle | ok | `enum_lifecycle` (`approved on` only exists on `Approved`) |
| M2 fields immutable; missing/wrong-type/nominal | ok | all five fail fixtures give the named error |
| M2 `T \| None` rules | ok | `record_optional_field_omitted`, `record_optional_fields` (explicit `None`, `= None` default, non-None default) |
| M2 non-exhaustive match | ok | `match_missing_case`, `match_guard_not_exhaustive`, `list_pattern_not_exhaustive` |
| M2 add required field | ok | 2 sites reported (a call and a helper) |
| M3 hooks / three posting failures | ok | declaration-site errors with the contract's signature in the note |
| M3 two rules, duplicate id | ok | `posting_two_rules` (2 entries, 2 ids), `catalog_duplicate_id` |
| M3 enumerate/lookup/dispatch | ok | `posting_two_rules` (`rule_ids`, `find_rule`, `entries_for`) |
| M3 two catalogs isolated; import registers nothing | ok | `catalog_isolation` (`empty` app runs 0 rules) |
| M3 no platform change for a new rule | ok | `ledger.ouro` is byte-identical in all four posting fixtures |
| M4 ledger rows (4–15, 17–30, 32–36) | ok | line ranges match `expected.stdout` exactly |
| M4 command + integration check | ok | `examples.rs` |

No `wrong fixture`, `weak` or `missing` rows.

### Step 3: §2 examples (`ouro run`, README command, one claim each)

| Example | Run | README cmd | Claim checked |
|---|---|---|---|
| primes | ok | ok | uses format specs and constants (read) |
| collatz | ok | ok | v0 subset |
| interest | ok | ok | 204→140 lines is true at commit d42f9d6; file is now 130 (later `except` change), left as is |
| ledger | ok | ok | 3 modules ok; `ledger.ouro` is **331** lines, not 300: **fixed**. Line ranges verified |
| calc | ok | ok | spot-checked via README/expected |
| orders | ok | ok | 4 modules, two contracts |
| report | ok | ok | output reproduced |
| grades | ok | ok | output reproduced |
| parse | ok | ok | 5 modules (syntax, lexer, parser, evaluator, main) ✓ |
| payroll | ok | ok | 5 modules ✓ |
| maze | ok | ok | 3 mazes (9x5, 7x5 no path, 61x31); run 0.072 s ✓ |
| life | ok | ok | 8 generations, 100x100×100 gens, 0.42 s ✓ |

### Step 4: §0 counts

12 examples ✓ (12 dirs). "0 error cascades": all 25 `.ouro` files in
`dogfood_budget.json` have `cascades: 0`, enforced by
`neovim_typing_examples_stays_within_cascade_budgets` ✓. JC-001…JC-022 ✓ (22
headings). 3 hand-written catalogs ✓ (ledger, orders, payroll). Requests
022/023/031/033/038/041/042 exist in §3. "Decided overnight" section exists
in `decisions.md`. Known-limits (4M–8M `==` depth) not re-measured.
Every `pass|fail|trap|warn/` name in the log resolves to a fixture except
history references: `fail/rt_107` (now `pass/rt_107`, the R9 row's old
"stopgap" text), `known/rt_114` (dir no longer exists) and
`pass/checked_mod_pow` (the log itself says it was never committed).

### build-log fixes made
1. "18 capture checks" → 51. 2. `neovim_lsp` test name. 3. `parity` test name.
4. M3 documented-command wording. 5. `ledger.ouro` 331 lines.
6. `cargo test` time (~2 min) and the alias-in-script note.

I built the clone with its own `target/` (not the shared dir) for the compiler;
generated programs used `~/repos/ouro-target`.

## Notes for controller
- Not a bug in the repo: this machine's `make` is a shell function that
  breaks `make -C`; plain `/usr/bin/make -C` works. Don't read it as a doc bug.
- `catalog_isolation` prints `None` for `lines[0]` on an empty list (the
  `empty` app) — that is the indexing-returns-`None` rule, and is snapshotted,
  just surprising to read.
- Optional: the R9 row in §4 still cites `fail/rt_107`–`rt_112` as the stopgap;
  those fixtures were since converted to `pass/` (the row says so). Left as is.
