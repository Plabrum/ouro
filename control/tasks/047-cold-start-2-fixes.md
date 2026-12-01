# 047: Fixes from cold-start round 2 (messages + guide)

Read `control/IMPLEMENTER.md`, the Result of
`control/tasks/045-cold-start-user-2.md` (error log, guide gaps, top
frictions), `control/requests/041-cold-start-evidence.md`, and the last
"Decided overnight" entry in `docs/decisions.md` ("Two more messages"),
which is the agreed wording. **Don't add language features.**

## Do

1. **`except` outside a binding** (`return xs[i] except: d`,
   `print(f(x) except: 0)`, `foo(a) except:` as a bare statement if that
   isn't already valid — check the docs/parser first): the message per
   decisions.md, at the `except` token, no cascade. `fail` fixtures.
2. **Tuple unpacking in a comprehension**: keep the headline; replace the
   note with the helper-with-`match` shape (two-line example). Re-snapshot
   and read.
3. **`docs/guide.md`** gaps from 045 (each with a tested example block +
   output where it makes sense):
   - top-level constants (what's allowed: literals? calls? annotations?
     — check decisions.md/v0.md and the compiler, document what is true);
   - `except` is statement-level only (binding form), with the bind-first
     rewrite;
   - "any/exists" and early-exit-from-a-scan idioms without `for`
     (comprehension + `len(...) > 0`, or a tail-recursive search returning
     `T | None`);
   - filtering `None` out of a list in a comprehension (`is not None`
     narrowing);
   - tuples flowing through comprehensions (the helper shape);
   - right-aligning a string with `{s:>40}` (format specs work on `str`).
   The guide test must pass.

Respect the machine limits. Before `IMPLEMENTER DONE`: `git merge mvp`,
suite green, `git status` clean, every file in your Result committed.

Done when the fixtures and guide test pass and the standard "Done means"
holds.

## Result

Changed (`compiler/src/syntax/parser.rs`, `docs/guide.md`, fixtures):

- `except` anywhere but the tail of a binding (`return xs[i] except: d`,
  `print(f(x) except: 0)`, bare `f(x) except:`) now reports "`except` can only
  follow a binding: `x = expr except: ...`" at the `except` token, with a
  note to bind first. One error each, no cascade. It is handled in
  `expected()`, so it applies wherever the parser meets a stray `except`.
  Fixtures: `except_after_expression`, `except_in_call_argument`,
  `except_after_bare_call`.
- Tuple target in a comprehension: headline "a comprehension's `for` binds
  one name" kept; the old inline "use `match`" became two notes showing the
  helper-with-`match` shape and the call from the comprehension. Fixture
  `comprehension_tuple_target`.
- Guide: new "Top-level constants" and "Searching and filtering without `for`"
  sections (any/exists, tail-recursive search, `is not None` filter, tuples
  via helper), an `except` binding-only paragraph, and a `{s:>8}` string
  example. All blocks are run by the guide test.

Judgment calls: constants are documented as I verified them (any expression,
including calls to user functions; order-independent; rebinding is an error).
The note's example is prose rather than a multi-line block, because notes
render on one line.

See it: `ouro check tests/fixtures/fail/except_after_bare_call.ouro`.
