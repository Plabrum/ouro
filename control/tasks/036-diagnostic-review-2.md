# 036: Diagnostic review, round 2

Read `control/IMPLEMENTER.md` and `control/tasks/027-diagnostic-review.md`
(the first round: its criteria and what it changed). Keep this short.

Review every `tests/fixtures/fail/**/*.stderr` added or changed since
the 027 merge (`git diff --name-only --diff-filter=AM 37f39fb..HEAD --
tests/fixtures/fail`), plus the `known/` and `trap/` stderr files added
since then. For each one check:

- it points at the right Ouro file, line and column (the span covers the
  thing that is wrong, not the whole statement);
- the message would make sense to a Python programmer who has never seen
  Rust; no Rust type names, rustc wording, `Option`/`Rc`/`i64` leaks;
- notes and help lines are correct and actionable (suggested code compiles);
- wording is consistent with the older messages for the same kind of error
  (e.g. format-spec errors, `*` errors, generic-inference errors).

Also run 5–10 deliberately broken variants of `examples/grades` (use
`.1f` on an `int`, `"#" * 2.0`, a missing `except`, a wrong field
name, a bad import) through `ouro check` and judge the output the same way.

Fix what's wrong (message text, spans, notes) in the compiler and
re-snapshot. Put a table in your Result: fixture → verdict (ok / fixed:
what). Any message you think is wrong but can't fix without a design call
goes under Notes for controller.

Respect the machine limits. Before finishing, `git merge mvp` and get the
suite green.

Done when the table is in your Result and the standard "Done means" holds.

## Result

Reviewed every fail fixture added/changed since 37f39fb (29) plus
`trap/str_repeat_overflow`, and ran 10 broken variants of `examples/grades`.

Fixed in the compiler (snapshots regenerated and read):

- `str * str` said "`*` doesn't work on `str`" with no labels, although `str * int`
  works and the other `*` errors say "can't use `*` on X and Y". Now
  "can't use `*` on `str` and `str`" with both operands labelled and the repeat note.
- Float/str given `0` or `,` ("needs an `int`") had no advice. Added notes:
  zero-padding / thousands separators only work on `int`; pad with a width like `{x:>8}`.
  Touches `fstring_spec_{comma_on_float,comma_on_str,precision_comma,precision_zero_pad,zero_on_float,zero_on_str}`.

| fixture | verdict |
|---|---|
| cascade_half_typed_binding, cascade_unclosed_match_subject | ok |
| float_times_int, float_times_str, list_times_int, str_times_float | ok |
| str_times_str | fixed: wording/labels consistent with other `*` errors |
| split_empty_sep | ok |
| fstring_spec_alternate, center, conversion, equals_align, fill, nested_width, underscore, sign, presentation_type | ok |
| fstring_spec_debug (`{total=}`) | ok, but see notes |
| fstring_spec_precision_d, _exp, _general, _no_digits, _no_f, _percent | ok (generic list of supported specs) |
| fstring_spec_precision_on_int, _on_str, _too_large | ok |
| fstring_spec_precision_comma, precision_zero_pad | fixed: added note |
| trap/str_repeat_overflow | ok (matches rt_002: no location) |

Grades variants (`ouro check`): `.1f` on int, `"#" * 2.0`, wrong field name,
unknown enum case, bad import, missing match case, missing argument, `/` on ints,
`int + str`: all ok (right span, did-you-mean where close). Missing `except`: see notes.

## Notes for controller

- Forgetting `except:` on `score = parse_int(...)` gives four errors (`score` might be
  `None` twice, then two follow-on type mismatches), none mentioning `except`. Wants one
  error plus a note "handle failure with `except:`" — needs a design call on the wording.
- `f"{total=}"` reports "unsupported format spec `=`"; it's Python's debug form, not a spec.
- `arg missing` errors underline the whole call; fine, but not a single token.
