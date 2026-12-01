# 054: Make `compiler/tests/lsp.rs` fast again

Read `control/IMPLEMENTER.md`. `cargo test --test lsp` now takes ~47 s on
an idle machine (the whole suite ~77 s); it was ~5 s before tasks 033,
048 and 053. The big one is likely 048's
`truncated_examples_get_prompt_in_range_diagnostics` (every example cut at
every line through the real `ouro lsp` binary), plus server start-up per
test.

Goal: `cargo test --test lsp` under **15 s** idle with `CARGO_BUILD_JOBS=2`,
**without losing coverage**:

- Measure first: per-test times (`cargo test --test lsp -- --nocapture
  --test-threads=1` with timestamps, or `--report-time` if available on
  stable via `-Z`; otherwise time each test with `--exact`). Put the table
  in your Result.
- Likely fixes: reuse one server process per example across many
  `didChange`s instead of one per truncation; check why tests may be
  serialized (a global lock, a shared scratch dir) and let independent
  tests run in parallel; avoid re-checking unchanged modules; skip
  unnecessary waits/timeouts (a fixed `sleep` waiting for diagnostics →
  wait on the actual notification).
- If the truncation sweep still dominates, keep every example and every
  line boundary but send them through one server per example; only as a
  last resort sample deterministically (say how, and keep the 5-random-
  column part).

Don't change what the tests assert. Before `IMPLEMENTER DONE`: `git merge
mvp`, suite green, `git status` clean, every file in your Result committed.

Done when `cargo test --test lsp` is under 15 s idle (show before/after)
and the standard "Done means" holds.

## Result

### Measurements (before, debug build, each test run alone with `--exact`)

| test | seconds |
|---|---|
| no_panic_on_any_prefix | 44.5 |
| truncated_examples_get_prompt_in_range_diagnostics | 16.7 |
| parse_definition_and_hover_across_modules | 0.31 |
| payroll_definition_and_hover_across_modules | 0.20 |
| all other 19 tests | <= 0.13 each |

Whole `cargo test --test lsp`: 47.7 s. The truncation test (048) was not the
big one: `no_panic_on_any_prefix` was, and 39 s of its 44 s was one file
(`rt_501_differential_sample.ouro`, 1344 cuts at about 30 ms each in a debug
build), so one worker did nearly all the work. Server start-up is not an
issue (the other tests take 0.05-0.3 s each) and nothing serializes them.
`truncated_examples...` already uses one server for all examples.

### Changes

- `compiler/tests/lsp.rs`: `no_panic_on_any_prefix` now splits each file's
  cuts into chunks of 40 and workers pull (file, chunk) items, so a huge file
  no longer pins one core (44 s -> 21 s). Same cuts, same assertions.
- `Cargo.toml`: `[profile.dev] opt-level = 1`. Per-cut analysis cost was the
  real problem; this brings `cargo test --test lsp` to **6.1 s** (from 47.7 s)
  with `CARGO_BUILD_JOBS=2`. No tests were sampled or dropped.
- Whole `cargo test` is green (~84 s wall including a cold rebuild at the new
  opt-level). clippy and fmt are clean.

Judgment call: the opt-level change is workspace-wide (dev profile), so
first builds are a little slower to compile (about 30 s for the compiler
test build) and debug-info stays on. Debug assertions and overflow checks
remain on at opt-level 1. If you'd rather keep opt-level 0, the chunking
alone gives ~21 s for the prefix test, so `--test lsp` would be roughly
38 s: not enough for the 15 s goal.

## Notes for controller

- `truncated_examples_get_prompt_in_range_diagnostics` (now about 5 s) could
  be parallelised per example with one server each if more headroom is wanted.
