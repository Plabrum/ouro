# 009: Red team v0

Your job is to **break Ouro's core thesis** (`docs/decisions.md`, "Core
principle"): if the checker accepts a program, it must not fail at runtime
except for the accepted failures (integer overflow, stack exhaustion, out of
memory, integer division by zero), must not print a wrong answer, and must
never make rustc reject the generated code. Every user-facing message must
point at Ouro source and never mention Rust.

The v0 compiler is complete through `ouro run` (`compiler/src/{syntax,sema,
codegen}`, `runtime/`). Read `docs/v0.md`, `docs/decisions.md`, and
`docs/architecture.md` "Lowering to Rust".

## Do

1. Attack systematically. Ideas, not a limit:
   - **Codegen holes:** name mangling (locals/functions named like Rust
     keywords, `self`, `Self`, `crate`, `main`, `std`, `core`, `ouro_rt`,
     non-ASCII identifiers, names differing only by case), deeply nested
     expressions, huge literals, string escapes and f-strings with quotes,
     braces, backslashes, unicode; keyword-argument reordering with side
     effects (`print` inside args) — evaluation order must be left to right
     as written; tail calls with keyword args, with args that refer to
     other params (`return f(b, a)` swap), with `-> None` functions, tail
     calls inside conditional expressions (are they really tail position?),
     inside `elif`s; narrowing that is unsound (narrow then something that
     *looks* like rebinding; narrowing in one branch leaking; narrowing via
     `or`/`not` mistakes) leading to an `unwrap` on None.
   - **Arithmetic:** every operator at the `i64` boundaries (`MIN // -1`,
     `MIN % -1`, `-MIN`, `MIN * -1`, `** 63`, `0 ** 0`, `(-1) ** big`);
     floor semantics on negatives; float formatting edge cases against
     Python's `repr` (`1e16`, `1e-5`, `0.1+0.2`, `-0.0`, `5e-324`, `inf`,
     `-inf`, `nan`), `int(float)` at the boundaries, `float(int)` for large
     ints; `str()` of all of these.
   - **Checker holes:** a program that type-checks but is ill-typed at
     runtime; missing-return analysis fooled (`if/elif` with no `else`, all
     arms returning); unreachable-code false negatives that make rustc
     complain about unreachable code or missing returns; discards; `None`
     typed values; `print` of an optional.
   - **Wrong output:** compare every program you can against `python3` (for
     the subset that is valid Python), especially printing and arithmetic.
   - **ICEs:** anything that makes the generated crate fail to build.
2. **Every hole becomes a fixture plus a fix.** Add a `tests/fixtures/pass/`
   (with `.stdout`), `trap/`, or `fail/` fixture named `rt_NNN_slug` that
   fails before your fix, then fix the compiler/runtime. If a fix would
   need a language decision, don't make it: add the fixture under
   `tests/fixtures/known/` (not run by the harness) and describe it under
   `## Notes for controller`.
3. Known finding to fix (R1): **stack exhaustion** currently prints Rust's own
   "thread '...' has overflowed its stack" text. Replace it with an Ouro
   message (`runtime error: stack overflow (recursion too deep)`, exit 101)
   — e.g. a `sigaltstack` + SIGSEGV handler in `ouro_rt` that checks the
   fault address against the guard page, or another robust approach.
   No Ouro location is required (architecture.md accepts that). Add a
   `trap/` fixture with non-tail deep recursion. Keep it fast.

## Done when

- A table in your Result lists every attack you tried, what happened, and
  the fixture name; every real hole is fixed or parked in `known/` with a
  reason.
- R1 fixed with a fixture.
- The standard "Done means" in `control/IMPLEMENTER.md` holds.

## Result

Three real holes, all fixed with fixtures. R1 is one of them. One finding is
parked in `known/` because it needs a language decision. Everything else held.
After review, merged `mvp` (the formatter, task 005), made every library
entry point safe on a small stack, and added a compiler panic hook.

### What changed

- **Stack overflow (R1)** (`runtime/src/lib.rs`, `stack_guard`): the thread
  that runs Ouro `main` gets its own alternate signal stack, and a
  `SIGSEGV`/`SIGBUS` handler runs on it. A fault within 1 MiB of that
  thread's stack low end (from `pthread_getattr_np`) prints
  `runtime error: stack overflow (recursion too deep)` and exits 101 using
  only async-signal-safe calls. Any other fault restores the default action
  and re-faults. The few C declarations are written by hand for Linux
  x86-64/AArch64, so the runtime still has no dependencies (generated
  projects have no lockfile, so adding `libc` would need registry access).
  Other platforms get a no-op.
- **Out of memory** (`ouro_rt::Allocator`, a `#[global_allocator]` that
  wraps `System`): a failed allocation prints `runtime error: out of memory`
  and exits 101. Before, it was the backend's own abort message with exit
  134, or a silent SIGKILL from the OOM killer. `ouro run` now also reports
  a program killed by a signal: `runtime error: the program was killed by
  the system (signal 9); it may have run out of memory`. The exit code is
  still 134.
- **Nesting limit** (`compiler/src/syntax/parser.rs`): expressions and
  blocks together nest at most `MAX_NESTING` = 200 levels, the same as
  Python's limit on nested parentheses. Beyond that, `ouro check` reports
  "this is nested too deeply". The limit is enforced in two places:
  - the parser counts real recursion (parens, calls, unary, `not`, `**`,
    conditional `else`, blocks) and each link of a left-assoc chain;
  - an iterative post-parse depth check catches mixed-precedence chains the
    counter underestimates.

- **Large stack for every entry point** (`compiler/src/stack.rs`): each
  stage recurses over the tree, and at the nesting limit a debug build
  needs more than the 2 MiB a test thread or language-server worker gets.
  `parser::parse`, `sema::analyze`, `codegen::rust::generate`,
  `check_file`, `compile_file` and `format_source` each run their work via
  `stack::with_large_stack`, which uses a 256 MiB scoped thread. It runs
  directly if the caller is already on one, so nested calls cost nothing,
  and a panic resumes in the caller. Callers, including the formatter tests
  and the future language server, need no stack handling. The `ouro` binary
  runs everything through the same wrapper.
- **Compiler panic hook** (`compiler/src/main.rs`): a compiler panic prints
  only `internal compiler error: the compiler stopped unexpectedly. This is
  a bug in Ouro, not in your program.` and exits 3. `OURO_ICE_DETAILS=1`
  adds the panic location for compiler developers.
  `OURO_TEST_INTERNAL_PANIC` forces a panic so a test can check this.

### How to see it

- `cargo test` covers all of it: `trap/rt_001`, `trap/rt_002`, `fail/rt_003`,
  `fail/rt_004`, `fail/rt_006`, and the `nesting_limit` parser test (100k
  parens, 100k-link chain, 5000 nested `if`s). These now run on the default
  test thread.
- `compiler/tests/deep.rs`: the deepest accepted program in six shapes goes
  through `parse`, `check_file`, `compile_file` and `format_source` (twice)
  on a default 2 MiB test thread. It also checks the compiler-panic output.
- `tests/fmt.rs` formats every fixture, the deep ones included.
- `trap/` fixtures whose name contains `out_of_memory` are built with
  `ouro build` and run under `ulimit -v` 2 GiB (`compiler/tests/fixtures.rs`),
  so they fail fast without touching real memory pressure.
- `ouro run tests/fixtures/trap/rt_001_stack_overflow.ouro` takes about
  0.5 s.

### Attacks

| # | Attack | What happened | Fixture |
|---|---|---|---|
| 1 | Deep non-tail recursion (R1) | Printed the backend's "thread 'main' has overflowed its stack", exit 134. **Fixed.** | `trap/rt_001_stack_overflow` |
| 2 | Out of memory (doubling a `str`) | Silent SIGKILL, or under a memory limit the backend's "memory allocation of N bytes failed" with exit 134. **Fixed.** | `trap/rt_002_out_of_memory` |
| 3 | Deep nesting: 5000 parens, a 3000-term `+` chain, 200k unary `-`, a 1M-link chain | The compiler itself crashed with the backend's stack-overflow text. Nested conditional expressions at about 600 levels or more crashed rustc's parser, giving an ICE. **Fixed** with the limit. | `fail/rt_003_nested_too_deeply`, `fail/rt_004_long_chain_too_deep`, `fail/rt_006_mixed_chains_too_deep`, unit `nesting_limit` |
| 4 | Deepest accepted program for each shape (parens, `-`, calls, reordered keyword calls, conditionals with and without parens, `not`, `**`, `+` chains, `str` chains, f-strings, nested `if`s) | All build and print the right answer. | none (sweep) |
| 5 | Tail call inside a conditional expression (`return f(..) if c else x`) | Not compiled to a loop. With a `str` argument it overflows the stack (now with the Ouro message). Language question. | `known/rt_005_tail_call_in_conditional_expression` |
| 6 | Mangling: parameters and functions named `Self`, `crate`, `std`, `core`, `ouro_rt`, `fn`, `loop`, `mut`, `ref`, `move`, `impl`, `unsafe`, `where`, `dyn`, `extern`, `super`, `Option`, `Some`, `self`, `type`, `match`, `case`, `__FILE`, `__t1`, `__s`, `f_main`, `v_x`; `é`/`ü`/`名前`; names differing only by case | OK. | none |
| 7 | String escapes (`\" \' \\ \t \n \r \a \b \f \v \0 \x7f ​ ́ \U0001F600`), raw Unicode, f-strings with quotes, `{{`/`}}`, backslashes, Unicode | Same as Python. | none |
| 8 | Keyword-argument reordering with `print` side effects: user calls, nested calls, `checked_*`, tail calls | Evaluated left to right as written. | none |
| 9 | Tail calls: `f(b, a)` swap, keyword swap, `-> None`, inside `elif`, narrowed optional parameters, 10M deep | Correct, matches Python. | none |
| 10 | Narrowing: `or`/`and`/`not`/De Morgan, leaks from one branch, `y = x is None; if y`, `(x is None) == False`, conditional expressions, parens, f-strings, `elif` early return | Sound. The unsound variants are all rejected. | none |
| 11 | Sibling branches binding the same name at different types | OK, separate locals. | none |
| 12 | `i64` boundaries: `MIN // -1`, `MIN % -1`, `-MIN`, `- -m`, `MIN * -1`, `2 ** 63`, `(-2) ** 63/64`, `(-3) ** 39/40`, `0 ** 0`, `(-1) ** big`, floor `//`/`%` signs | Right values, or overflow traps at the right column. | none |
| 13 | 1500 random int ops near the boundaries vs `python3`, plus 25 overflowing ones | Identical. Every overflow traps. | none |
| 14 | Float `repr`: about 1700 values (random bit patterns, powers of ten, `5e-324`, `1e16`, `1e22`, `2**63`), plus literal forms (`1_000.5`, `1E5`, `0.5e-3`, `1e-400`) | Identical to Python. | none |
| 15 | `int(float)` / `float(int)` boundaries, `int(inf)`, `int(nan)` | Correct. `int(nan)` traps by design (task 004); see notes. | none |
| 16 | Missing return with `if`/`elif` and no `else`; `None`-typed values; `return none_call()`; discards; printing `None` vs optionals | Correctly accepted or rejected, and the output is right. | none |
| 17 | Generated-Rust shapes: reordered keyword calls (Rust blocks) used as `if` conditions, under `not`, before `is None`, in f-strings and `==` | Build and run correctly. | none |
| 18 | 5000-arm `elif` chain | Builds (about 2 s) and is correct. | none |
| 19 | Existing pass fixtures vs `python3` | Same, except where Python hits its recursion limit or lacks `checked_*`. | none |
| 20 | Mutation fuzzing: 6000 mutated fixtures through `ouro check`; 480 mutants that check, through `ouro run` | No compiler panic, no ICE, no non-Ouro runtime failure. | none |
| 21 | Duplicate parameters, functions, `main`; `a = a`; `print(_)` | Rejected with Ouro diagnostics. | none |
| 22 | Lexer: `007`, `1__0`, BOM, CRLF, no final newline, NUL in a string, invalid UTF-8 | All handled. `007` and `1__0` are accepted although Python rejects them (see notes). | none |
| 23 | Grep user-facing strings for "Rust"/"rustc" | None found. | none |
| 24 | (After merging `mvp`) Formatter and library entry points on a default-size thread with the deep fixtures | `tests/fmt.rs` hit "fatal runtime error: stack overflow". **Fixed**: every entry point brings its own large stack. | `compiler/tests/deep.rs`, `tests/fmt.rs` |
| 25 | A compiler panic | Would have printed the backend's panic message before the ICE line. **Fixed** with a panic hook. | `deep.rs::compiler_panic_prints_only_the_ouro_message` |

### Judgment calls

- **Nesting limit of 200**, counting statements and expressions together.
  It matches Python's parenthesis limit and leaves margin below rustc's own
  failure point (about 600 nested conditional expressions, each about 3 Rust
  levels deep).
- **Where the limit is reported:** the parser error points at the token that
  crosses the limit. The post-parse check points at the innermost statement.
- **The R1 handler is Linux-only, with hand-written FFI** rather than a
  `libc` dependency, as explained above.

## Notes for controller

- **Tail call in a conditional-expression arm** (`known/rt_005`): is
  `return f(x) if c else y` promised to be a loop? The arms are in tail
  position, but codegen only loops on `return f(...)` itself. Lowering it
  is a small change in codegen (split it into an `if` at the `return`).
- **`int(nan)` traps** (decided in task 004). That is not on the
  accepted-failure list in `decisions.md`, and it is data-dependent like
  integer division by zero. Either add it to the list, or make `int(float)`
  return `int | None`.
- **Float `**` follows IEEE where Python raises:**
  - `0.0 ** -1.0` gives `inf` (Python raises ZeroDivisionError);
  - `10.0 ** 400` gives `inf` (Python raises OverflowError);
  - `(-8.0) ** 0.5` gives `nan` (Python returns a complex number).

  This is consistent with the float-division decision, but worth
  confirming.
- **The lexer accepts `007` and `1__0`.** Python rejects both, and `010`
  may be read as octal by Python 2 habits.
- `f"{"a"}"` (Python 3.12 nested quotes) reports "this `{` ... is never
  closed", which misleads. Triple-quoted strings give a generic
  argument-list error.
- **Build-directory collision:** `Foo.ouro`/`foo.ouro` (and `a-b.ouro`/`a_b.ouro`)
  in one directory share `.ouro/build/<sanitized stem>`. Package names
  differ, so sequential runs are fine, but two concurrent `ouro run`s can
  race and run the other program's code.
- **A stack overflow inside the compiler** (as opposed to a panic) would
  still abort with the platform's message. The nesting limit plus the
  256 MiB stack make it unreachable for any input the parser accepts. If
  that ever stops being true, the runtime's `stack_guard` could be reused
  in the compiler.
- **The diagnostic renderer prints very long source lines in full** (for
  example 5000 parens). This is cosmetic.
- **`str(x)` rejects optionals, while `print` and f-strings accept them.**
  This may be intended.
