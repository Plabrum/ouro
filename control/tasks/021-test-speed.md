# 021: Bring `cargo test` time back down

`cargo test --test lsp` now takes ~100 s in a debug build, almost all in
`no_panic_on_any_prefix` (every fixture cut at every line and every 3rd
character, through `analyze`, `format` and hover). It grows with every
fixture. Target: the whole `cargo test` under ~30 s on this 4-core machine,
without losing the property being tested.

## Do

- Measure first (`cargo test --test lsp -- --nocapture` with timings), and
  say in your Result where the time goes.
- Likely fixes, in order of preference: cut at every line plus a fixed
  sample of character offsets per file (deterministic, e.g. ~20 per file)
  instead of every 3rd character; exclude the deliberately huge
  deep-nesting fixtures from the per-offset sweep (keep one cut each, since
  `tests/deep.rs` covers them); run files in parallel; avoid spawning a new
  256 MiB thread per call when already on a large stack.
- Keep a full, exhaustive sweep available behind an env var
  (`OURO_EXHAUSTIVE_PREFIX=1`) and run it once before you finish to show it
  still passes.
- Don't change compiler behaviour.

## Done when

Whole `cargo test` time before/after reported; the standard "Done means"
holds.

## Result

**Where the time went.** `no_panic_on_any_prefix` took 83 s of a ~113 s
`cargo test` (everything else summed to ~15 s). Each of ~10k prefixes ran
`analyze` + `format` + `hover` serially, and each of those called
`with_large_stack`, spawning a fresh 256 MiB thread because the test thread
wasn't already large.

**What changed** (only `compiler/tests/lsp.rs`; no compiler changes):
- Cuts are every line boundary plus 20 evenly spaced character offsets per
  file (deterministic) instead of every 3rd character.
- Fixtures matching `*too_deep*` (the three `rt_00x` deep-nesting ones,
  covered by `tests/deep.rs`) get only 3 cuts (full, 1/2, 1/3).
- Files are processed in parallel (one worker per core), each worker running
  inside a single `with_large_stack`, so the entry points reuse that stack
  instead of spawning a thread per call.
- `OURO_EXHAUSTIVE_PREFIX=1` restores the old sweep (every line, every 3rd
  char, deep fixtures included).

**Timings.** `cargo test --test lsp`: 83 s -> 1.9 s. Whole `cargo test`
(warm build): ~113 s -> ~10 s wall. Exhaustive sweep
(`OURO_EXHAUSTIVE_PREFIX=1 cargo test --test lsp no_panic`): passes, 13 s
(parallelism helps there too).

**Judgment call.** The deep-fixture match is by filename substring
`too_deep`; a new huge fixture needs that in its name to be thinned.
