# 042: Diagnostics for Python habits; per-command `--help`

Read `control/IMPLEMENTER.md`, the Result of
`control/tasks/041-cold-start-user.md` (the error log table: the "a better
message would say" column), and the last "Decided overnight" entry in
`docs/decisions.md` ("Messages for Python habits"), which is the agreed
behaviour. Keep the house style of neighbouring messages (headline, labels,
`= note:`).

## Do

1. Method-call syntax on a built-in type (`s.split(" ")`, `"-".join(xs)`,
   `s.strip()`, `xs.append(1)`, `s.upper()`): headline stays "`str` has
   no method `split`" style or similar, plus a note naming the free
   function and its argument order when one exists
   (`split(s, sep)`, `join(parts, sep)`, `strip(s)`, `chars(s)`,
   `len(s)`), and "Ouro has no methods on built-in types" otherwise. For
   `xs.append(x)`: note that lists are immutable; `xs + [x]`.
2. `{` where an expression starts (`counts = {}`, `{"a": 1}`, `{1, 2}`):
   "Ouro has no dict or set literals" + note "use a list of records or
   tuples". No cascade after it.
3. `for` statement: keep the recursion advice, add "or a list
   comprehension `[f(x) for x in xs]` to build a list".
4. Built-in used as a value (`max(words, key=len)`, `f = len`): lead with
   "functions can't be used as values yet"; keep the rest as a note.
5. `ouro <cmd> --help` (and `-h`) prints usage for that command: its
   arguments, flags and one line on what it does, for every command.
   Add a CLI test in `compiler/tests/cli.rs`.

A `fail` fixture for each message shape (re-snapshot existing ones the
change touches, and read every re-snapshot). Also run the 041 programs'
original Python-ish attempts (in its error log) through `ouro check` and
paste the new output in your Result.

Respect the machine limits. Before finishing, `git merge mvp` and get the
suite green. Before `IMPLEMENTER DONE`: `git status` clean, every file in
your Result committed.

Done when the above tests exist and pass and the standard "Done means"
holds.

## Result
### What changed
- `compiler/src/sema/check.rs`: method calls on built-in types (str, int, float, bool, Date, list, tuple) keep the "a `str` has no method `x`" headline and add a note: the free function and argument order for `split(s, sep)`, `join(parts, sep)`, `strip(s)`, `chars(s)`, `len(x)`; "lists are immutable; build a new list with `xs + [x]`" for `append`; otherwise "Ouro has no methods on built-in types". A built-in used as a value now leads with "functions can't be used as values yet", with "`len` is a built-in function; call it with `len(...)`" as the note.
- `compiler/src/syntax/parser.rs`: `{` where an expression starts reports "Ouro has no dict or set literals" + note "use a list of records or tuples", skips the whole bracketed literal, no cascade. The `for` message gains ", or a list comprehension `[f(x) for x in xs]` to build a list".
- `compiler/src/main.rs`: `ouro <cmd> --help` / `-h` prints that command's own usage for check, fmt, lsp, run, build, emit. `ouro --help` is unchanged.
- Tests: `compiler/tests/cli.rs` (per-command help); fail fixtures `py_method_str`, `py_method_list`, `py_dict_literal`, `py_for_loop`, `py_builtin_value`. No existing snapshot changed after `UPDATE_SNAPSHOTS=1` (checked with `git status`). `mvp` merged; `cargo test`, clippy and fmt clean.

### 041 Python-ish attempts through `ouro check` (new output)
```
error: a `str` has no method `split`   (TEXT.split(" "))
   = note: Ouro has no methods on built-in types; call the function `split(s, sep)`
error: `max(...)` doesn't take keyword arguments   (max(words, key=len))
error: functions can't be used as values yet       (key=len)
   = note: `len` is a built-in function; call it with `len(...)`
error: Ouro has no dict or set literals            (counts = {})
   = note: use a list of records or tuples
error: `for` loops don't exist in Ouro; use recursion (a self call in `return` position compiles to a loop), or a list comprehension `[f(x) for x in xs]` to build a list
error: a `str` has no method `join`                ("\n".join(words))
   = note: Ouro has no methods on built-in types; call the function `join(parts, sep)`
```
(Full carets and source lines are in each fixture's `.stderr`.)

### Judgment calls
- Method note wording: "Ouro has no methods on built-in types; call the function `…`" for all free-function cases.
- Only built-in functions get the new "functions can't be used as values" headline; user-defined functions used as values keep their old message (task said built-ins).
- Method notes apply to Type::Int/Float/Bool/Str/Date/List/Tuple only, not enums or optionals.

## Notes for controller
- `max(words, key=len)` still reports "`max(...)` doesn't take keyword arguments" with no note about folding with a recursive function (041 suggested one); not in this task.
- User-defined functions used as values still lead with "`f` is a function; call it with …".
