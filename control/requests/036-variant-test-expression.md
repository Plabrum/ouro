# 036: no cheap way to ask "is this value that variant?"

**Hit by:** `examples/parse`. **Tier: C** (controller to decide).

Wanted, in the parser's operator loop, something like
`if token is Symbol("+"):` or `if next.token matches Symbol(text):`.

Wrote instead: three helpers in `examples/parse/parser.ouro`,
`token_of(ts) -> Token`, `symbol_of(ts) -> str` and `name_of(ts) -> str`
(about 26 lines), each a `match` with `case Symbol(text): return text` and
`case _: return ""`, so callers compare strings (`symbol_of(rest) == "+"`).
They are called about 15 times. The cost is mostly indirection: the token is
turned back into text to test it.

`parse` hit it. A test expression for a variant (and its payload) would
remove the helpers; without it, any recursive-descent parser needs them.

(The `checked_mod` / `checked_pow` part was split out to request 037.)

## Triage (controller)

Tier C: new syntax for testing a variant. Sent to the judgment-call agent.

## Judgment (JC-019)

Not built. `Token` can derive `Eq` (`enum Token implements Eq:`), so
`next(ts) == Token.Symbol("+")` already tests variant and payload with no
string round trip. Extraction of a payload stays a `match` with a `case _:`
arm. Follow-up for the `parse` example: derive `Eq` on `Token`, replace the
`symbol_of(...) == "..."` sites, and keep one extractor. Revisit only if a
second example needs an inline test of a non-`Eq` payload or a bound name at 5
or more sites. See `docs/judgment-calls.md`, JC-019.
