# 008: v0 example programs and the examples harness

You are writing Ouro programs **as a real user would**, to find out whether
v0 is pleasant to write. Start from the problem, not from the features you
know already work. The compiler (`ouro check`, `ouro run`, `ouro fmt`) exists.
Read `docs/design.md`, `docs/v0.md` ("Language in v0") and
`docs/decisions.md` so you know what Ouro intends to be, then write.

## Build

1. **Examples harness**: a Rust integration test that, for every directory
   `examples/NAME/`, runs `ouro run examples/NAME/main.ouro` and compares
   stdout with `examples/NAME/expected.stdout` (exit code 0, empty stderr),
   runs `ouro fmt --check` on the directory, runs `ouro check` and requires
   no warnings, and parses every `.ouro` file with the tree-sitter grammar
   with no ERROR/MISSING nodes (reuse the parity test's helper if there is
   one). Generated programs build in the shared target dir.
2. Three examples, v0 subset only (single file; no records, lists, enums):
   - `examples/primes/`: print the primes below 100 in rows of ten,
     right-aligned in fixed-width columns, then the count and the sum, and
     the 10,000th prime. (Number formatting by hand: v0 f-strings have no
     format specs.)
   - `examples/collatz/`: for each n in 1..30 print the Collatz stopping
     time, then the n below 1,000,000 with the longest chain and its length.
     Must finish in a few seconds.
   - `examples/interest/`: a bank-interest schedule. A balance in integer
     cents compounding monthly at a rate in basis points, with a monthly
     deposit, printing a year-by-year table with money formatted as
     `$12,345.67`; then a function that finds how many months until a target
     balance is reached, returning `int | None` (None if never reached within
     100 years), and a demonstration that a huge balance hits
     `checked_mul`/`checked_add` returning None and is reported cleanly
     instead of trapping.
   Each has `main.ouro`, `expected.stdout` (verify the numbers independently,
   e.g. with a short Python script you don't commit, and say so in your
   Result), and a `README.md`: what it does, how to run it
   (`ouro run examples/NAME/main.ouro`), which parts of the language it
   exercises, and **what was awkward**.
3. **Language requests.** Whenever Ouro can't do something you naturally
   wanted, or makes it awkward, don't silently work around it: write
   `control/requests/NNN-slug.md` (numbering: use `0NN` starting at the next
   free number in that directory; you are allowed to create files there)
   with: the Ouro code you wanted to write, what you had to write instead,
   which example hit it, and your suggested tier (A: already in the docs,
   not built; B: small, unspecified, one obvious answer; C: changes the
   language's direction). The controller triages; you just report. Then work
   around it in the example.
   Also report compiler bugs you hit (wrong output, bad diagnostics,
   crashes) as requests with tier "bug", with a minimal reproduction.

## Done when

- `cargo test` runs the three examples through the harness and they pass.
- Each README lists what was awkward (or says honestly that nothing was).
- Requests filed for every awkward spot and every bug.
- The standard "Done means" in `control/IMPLEMENTER.md` holds. Do **not**
  fix compiler bugs yourself; report them.

## Result

**What changed**

- `examples/primes`, `examples/collatz`, `examples/interest`: `main.ouro`,
  `expected.stdout`, `README.md` each. v0 subset only, single file. Each
  README says what was awkward and points to the matching request.
- `compiler/tests/examples.rs`: the examples harness. For every
  `examples/NAME/` it requires `main.ouro`, `expected.stdout` and
  `README.md`; runs `ouro run` (exit 0, empty stderr, stdout equals
  `expected.stdout`); runs `ouro check` on every `.ouro` file and requires
  no output at all (so no warnings); runs `ouro fmt --check` on the
  directory; and parses every `.ouro` file with the tree-sitter grammar (no
  ERROR/MISSING nodes; `OURO_SKIP_TREE_SITTER=1` skips it, as in
  `editors.rs`). `UPDATE_SNAPSHOTS=1` rewrites `expected.stdout`. Programs
  build in the shared target dir (`OURO_TARGET_DIR` or `~/repos/ouro-target`).
- `compiler/tests/common/mod.rs`: the tree-sitter helpers moved out of
  `editors.rs` unchanged (now `pub`) so both tests share them.
  `editors.rs` keeps its tests and `parity_files`.
- Requests `control/requests/003`–`009`:
  - 003 top-level constants (A)
  - 004 `len(s)` and `s * n` (B)
  - 005 f-string format specs (B, or C if extensible)
  - 006 `except` on `T | None` (A, Proposed)
  - 007 bug: `x = f"{"a"}"` also reports "unknown name `x`" (cascade)
  - 008 bug: `ouro fmt --help` tries to read a file named `--help`
  - 009 friction that v1's tuples, enums, records and lists remove (A,
    evidence only)

**How to see it**

```
ouro run examples/primes/main.ouro     # also collatz, interest
cargo test --test examples
```

Sabotaging an expected output (`27: 112`) makes the harness fail with a
diff. All three expected outputs were checked against an independent
Python script (kept out of the repo). The interest check uses `Decimal`
half-up rounding, not the program's integer trick, and Python's own `,`
and `:>N` formatting. All three matched exactly. Collatz takes about 1.3 s;
primes about 0.6 s, including the build.

**Judgment calls**

- "1..30" read as 1 to 30 inclusive. "Stopping time" is the number of steps
  to reach 1 (27 → 111); the longest chain is reported in the same unit
  (837799 → 524 steps).
- Interest: annual rate in bps, monthly interest
  `round_half_up(balance * bps / 120000)`, interest before the deposit.
  Every step uses checked arithmetic, so `months_until`'s `None` also covers
  overflow. The comment says so, and request 009 explains why v0 can't say
  better. The overflow demo calls `next_balance` directly, so its `None` only
  means overflow: one case overflows in `checked_mul`, one in `checked_add`,
  and one doesn't overflow.
- The harness's tree-sitter check repeats what `editors.rs`'s parity test
  already does for `examples/**`, because the task asked for it. It's a
  separate `#[test]`, so a grammar gap shows up as an example failure too.

## Notes for controller

- `ouro run` leaves an `examples/NAME/.ouro/` build directory beside the
  source (gitignored). The harness only looks at files. `editors.rs`'s
  `parity_files` walk descends into those directories, which is harmless
  today because they contain no `.ouro` files.
- I first thought an f-string error was printed twice. It wasn't: the second
  copy came from `ouro fmt --check` run right after. Not filed.
