# 004: Rust codegen, runtime crate, `ouro run` / `ouro build`

v0 milestone 3 (`docs/v0.md` §3). Read `docs/architecture.md` sections
"Lowering to Rust" (Values, Functions and control flow, Arithmetic and
traps), "The generated Cargo project", and "CLI". The front end and checker
already exist (`compiler/src/syntax`, `compiler/src/sema`).

## Build

1. **Runtime crate** `runtime/` (`ouro_rt`): `Loc { file, line, col }`,
   trapping helpers for `int` `+ - * ** // %` and unary `-` (checked
   arithmetic; floor semantics for `//` and `%`; zero divisor traps;
   `int ** negative` traps), `checked_add/sub/mul/div` returning `Option<i64>`,
   Python-style printing and `str()` formatting (`True`/`False`, `None`,
   floats like Python's `repr`: `1.0`, `0.1`, `1e+16`, `inf`, `nan`), and
   `float -> int` conversion that traps on NaN/out-of-range (that's an
   overflow). A trap prints
   `runtime error: integer overflow at path/to/file.ouro:14:12` to stderr and
   exits with status 101 (or another fixed nonzero code; document it).
   `str` is `Rc<str>`.
2. **Codegen** `compiler/src/codegen/`: typed IR/AST → Rust source, per
   architecture.md. Self tail calls (`return f(...)` where `f` is the
   enclosing function) become a `loop` with `mut` params, evaluating every
   argument into temporaries first. Narrowed uses `unwrap` (proved safe).
   Name-mangle to avoid Rust keywords and runtime prefixes. f-strings use the
   runtime's formatter. The generated `main` runs the Ouro `main` on a thread
   with a large stack (e.g. 256 MiB) and joins it.
3. **Project** `compiler/src/codegen/project.rs`: writes the generated Cargo
   project to `<project>/.ouro/build/` (for a single file `foo.ouro`, use
   `.ouro/build/` next to it; add `.ouro/` to `.gitignore`), with a path
   dependency on the runtime crate. Locate the runtime via a path baked in at
   compile time (`env!("CARGO_MANIFEST_DIR")/../runtime`) — fine for tonight.
   Release profile per architecture.md (`panic = "abort"`, overflow checks
   off). Build with `cargo build --release --quiet` with `CARGO_TARGET_DIR`
   from `OURO_TARGET_DIR` env var, defaulting to `~/repos/ouro-target`. Give
   each generated crate a unique package name derived from the program path
   so binaries don't collide in the shared target dir.
4. **CLI**: `ouro run <file>` (check → codegen → build → run, forwarding
   stdout/stderr and the exit code), `ouro build <file> [-o out]`,
   `ouro emit <file>` (print generated Rust). `run`/`build` require
   `def main() -> None`; a missing `main` is an error pointing at the file
   ("no `main` function: add `def main() -> None:`"). Compile errors stop
   before codegen. If `cargo build` fails, print
   `internal compiler error: generated code failed to build. This is a bug in
   Ouro, not in your program.` plus a path to a log file holding the rustc
   output — never rustc output itself — and exit with a distinct code.
   No other output from cargo should reach the user (silence progress lines).
5. **Fixtures**: the harness now also runs every `pass/` fixture with
   `ouro run` and compares stdout with `NAME.stdout` (snapshot, regenerated
   by `UPDATE_SNAPSHOTS=1`). Add a `tests/fixtures/trap/` directory:
   `NAME.ouro` + `NAME.stderr` (expected stderr) + exit code check, run with
   `ouro run`. To keep test time sane, build fixtures in parallel or reuse
   the shared target dir; note the total time in your Result.

## Fixtures to add

- `pass/`: `arith_smoke` (every operator incl. floor `//`/`%` on negatives,
  `**`, float formatting), `recursion_fib`, `tail_loop_deep` (a self tail
  call that iterates 10,000,000 times — it must not overflow the stack),
  `optional_narrowing_run`, `fstring_formatting`, `checked_ops`
  (`checked_add` overflow → None, `checked_div` by zero → None).
  Give the existing pass fixtures `.stdout` snapshots too.
- `trap/`: `overflow_add`, `overflow_mul`, `overflow_neg` (negating a
  parameter that holds `-9223372036854775808`), `div_by_zero`, `mod_by_zero`, `pow_negative`,
  each naming the right Ouro file:line:col.
- `fail/`: `run_no_main` if the harness can express "run fails at compile
  time" (otherwise a unit test).
- An ICE test: a unit test that feeds deliberately broken Rust to the build
  step (e.g. via a test-only hook) and asserts the user-facing message is the
  ICE text and contains no rustc output.

## Done when

- `cargo run -p ouro -- run tests/fixtures/pass/recursion_fib.ouro` prints
  the right output with nothing else on the terminal.
- All pass fixtures run and match their stdout snapshots; all trap fixtures
  match; the deep tail loop finishes.
- A short "Running programs" section in a new top-level `README.md` documents
  the one command to build and run a program from a fresh checkout.
- The standard "Done means" in `control/IMPLEMENTER.md` holds.

## Result

**What changed**

- `runtime/` (`ouro_rt`): `Loc`, trapping `add/sub/mul/neg/floordiv/modulo/pow`
  (floor semantics, zero divisor and negative exponent trap),
  `checked_add/sub/mul/div` (`checked_div` floors like `//`), `float_to_int`
  (truncates; traps on NaN and out of range), `str_concat`, the `Show` trait
  for Python-style text (`True`, `None`, floats like `repr`), `to_str`,
  `print`, and `run_main` (Ouro `main` on a 256 MiB-stack thread). A trap
  prints `runtime error: <what> at file:line:col` and exits **101**
  (`TRAP_EXIT_CODE`). Unit tests cover float formatting and floor semantics.
- `compiler/src/codegen/rust.rs`: typed AST → one Rust crate root. Reads the
  checker's side tables (`expr_types`, `coercions`, `unwraps`); there is no
  separate IR yet. Self tail calls → `loop` with `mut` params, arguments
  into temporaries first. Keyword arguments out of order are evaluated into
  temporaries in source order. Narrowed uses → `.unwrap()`. Coercions into
  `T | None` → `Some(..)` / `None`. f-strings and `print` use `ouro_rt::Show`.
- `compiler/src/codegen/project.rs`: writes the Cargo project, builds with
  `cargo build --release --quiet` into `$OURO_TARGET_DIR` (default
  `~/repos/ouro-target`), files only rewritten when they change. Build
  failure → `BuildError::Ice` (the required message plus a log path).
- `lib.rs`: `compile_file` (check → missing-`main` error → codegen).
  `main.rs`: `ouro run`, `ouro build <file> [-o out]`, `ouro emit`.
  `ouro check <dir>` now skips hidden directories (the `.ouro/` build dirs).
- Fixtures: pass `arith_smoke`, `recursion_fib`, `tail_loop_deep`,
  `optional_narrowing_run`, `fstring_formatting`, `checked_ops`; `.stdout`
  snapshots for every pass fixture; `trap/` with the six required fixtures;
  `fail/run_no_main`. Harness: pass fixtures are also run and compared with
  `.stdout`; `trap/` checks stderr + exit 101; `fail/run_*` use `ouro run`.
  Fixtures run on 4 threads. Extra tests: `ouro run` prints only program
  output, `ouro build -o` writes a working binary, compile errors stop
  before codegen. ICE unit test:
  `codegen::project::tests::broken_generated_code_is_an_internal_error`.
- `README.md` with "Running programs"; `.ouro/` in `.gitignore`.

**How to see it**

`cargo run -q -p ouro -- run tests/fixtures/pass/recursion_fib.ouro`
prints `0 1 1 55 75025` / `100000` and nothing else. `cargo test` runs all
fixtures. Every pass fixture whose source is also valid Python was run with
`python3` too, and the outputs were identical (all except `checked_*`, which
Python lacks, and the deep recursions, which Python can't do).

**Test time:** fixture tests take ~2.4 s with a cold (empty) target dir and
~0.5 s warm. The whole `cargo test` takes ~3 s after the compiler is built.

**Judgment calls**

- Build dir is `.ouro/build/<stem>/`, not `.ouro/build/`: several programs
  in one directory (all the fixtures) would otherwise overwrite each other's
  project and could not build in parallel. `.ouro/` gets its own
  `.gitignore` (`*`), so user projects don't commit it either.
- Names: every Ouro function is `f_<name>` and every local `v_<name>`
  (non-ASCII names escaped injectively), so keywords, `main`, and the
  compiler's `__` names can't collide. Runtime items use absolute paths.
- Exit codes: 1 compile errors (incl. missing `main`), 2 usage/IO, **3 ICE**,
  101 runtime error. A program killed by a signal → `ouro run` exits 134.
- Messages: `division by zero` for `//`, `modulo by zero` for `%`,
  ``negative exponent in `**` on `int` ``, ``can't convert `nan` to `int` ``
  for `int(nan)`, and `integer overflow` for `int(inf)` and out-of-range floats.
- Trap column: the operator (`a + b` → the `+`); for `int(x)`, the call.
- `-5` on a literal is folded to a constant (it can't trap).
- `ouro build` without `-o` writes `./<stem>` in the current directory.
- `ouro run`/`build`/`emit` take one file; a directory is a clear error.

## Notes for controller

- Float `/` by zero and `0.0 ** -1.0` give `inf` (IEEE); Python raises.
  The docs don't say which Ouro wants.
- Stack overflow (deep non-tail recursion beyond 256 MiB) aborts with Rust's
  own "has overflowed its stack" message, which mentions neither Ouro nor a
  location. architecture.md accepts the missing location for now, but the
  text itself is Rust's. A guard-page handler in `ouro_rt` could replace it.
- The ICE log path and `cargo` are located via the build machine's paths
  (`env!("CARGO_MANIFEST_DIR")`), as the task allows for tonight.
- Runtime error paths are the path as given on the command line, as for
  diagnostics; a binary from `ouro build` run from elsewhere still prints
  that path.
