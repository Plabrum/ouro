# Ouro

Ouro is a statically typed, functional language with Python's syntax. The
compiler is written in Rust and compiles Ouro programs to native binaries.
See `docs/` for the design (`design.md`, `decisions.md`, `architecture.md`).

## Running programs

From a fresh checkout, with a Rust toolchain (`cargo`) installed:

```sh
cargo run -q -p ouro -- run path/to/program.ouro
```

This checks the program, compiles it, and runs it. A program is one
`.ouro` file with a `def main() -> None:` function. Other commands:

```sh
cargo run -q -p ouro -- check program.ouro            # report errors only
cargo run -q -p ouro -- build program.ouro -o prog    # write a binary
cargo run -q -p ouro -- emit program.ouro             # show generated code (compiler debugging)
```

Notes:

- Generated build files go in a `.ouro/` directory next to the program (it
  ignores itself in git). Compiled programs share one build cache:
  `$OURO_TARGET_DIR`, or `~/repos/ouro-target` when that is unset.
- A runtime error such as integer overflow or division by zero prints
  `runtime error: integer overflow at program.ouro:14:12` and exits with
  status 101.
- Exit codes of `ouro` itself: 1 the program has errors, 2 bad usage or an
  unreadable file, 3 internal compiler error.

## Tests

```sh
cargo test                      # unit tests and every fixture under tests/fixtures
UPDATE_SNAPSHOTS=1 cargo test   # rewrite .stdout/.stderr snapshots (review the diff!)
```
