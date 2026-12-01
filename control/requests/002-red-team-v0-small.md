# 002: Small gaps from the v0 red team (task 009)

Triage of the red team's notes. Tier B items are built in a cleanup task and
recorded in `docs/decisions.md` ("Decided overnight").

| Item | Tier | Decision |
|---|---|---|
| `return f(x) if c else y`: the arm isn't compiled as a tail call (`tests/fixtures/known/rt_005`) | B | Arms of a conditional expression that is itself in `return` position are tail position. Lower to an `if` at the return. |
| Lexer accepts `007` and `1__0` (Python rejects both) | B | Reject leading zeros on non-zero decimal literals and doubled/trailing `_`, with Python's wording. |
| Float `**` follows IEEE (`0.0 ** -1.0` → `inf`, `(-8.0) ** 0.5` → `nan`) | B | Keep IEEE, same as float `/` by zero (already recorded). |
| `str(x)` rejects optionals while `print`/f-strings accept them | B | Make `str()` accept the same types as f-strings (`str(None)` is `"None"`), so the three agree. |
| `f"{"a"}"` reports "this `{` is never closed" | bug | Better message: nested quotes of the same kind aren't supported inside f-strings; use the other quote. |
| `Foo.ouro` / `foo.ouro` (and `a-b`/`a_b`) share a build dir; concurrent runs can race | bug | Derive the build dir from a hash of the canonical path, like the package name. |
| No panic hook: a compiler panic would print backend panic text | bug | Sent back to 009 (panic hook prints only the ICE text). |
| Very long source lines printed in full in diagnostics | cosmetic | Truncate around the caret. Low priority. |
