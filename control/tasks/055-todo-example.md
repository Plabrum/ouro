# 055: `examples/todo` — a task tracker with undo

Write a new example app the way a real user would: start from the problem.
Read `control/IMPLEMENTER.md` and **`docs/guide.md`** (use it as your
reference; consult `docs/decisions.md` only where the guide is silent and
note each time). Skim one existing example's README for style.

## The program

A to-do tracker driven by a list of commands embedded in the program
(strings like `"add 2026-12-03 high Buy milk"`, `"done 2"`,
`"undo"`, `"list due-before 2026-12-05"`, `"list priority high"`,
`"rename 3 Call the bank"`, `"undo"`, `"undo"`, …, including bad commands:
unknown verb, bad date, missing id, undo with empty history). It:

- parses each command into an enum (`Result` for parse errors, reported with
  the command's number);
- applies it to the state (a record holding the task list and the next
  id), keeping a **history of previous states** so `undo` restores the
  last one exactly — write the history as a small **generic** type of your
  own (e.g. a `Stack[T]` record with `push`/`pop` functions in its own
  module), since immutable states make undo natural;
- prints the result of each `list` command as an aligned table (id,
  due date, weekday name, priority, title, done mark), ordered by due date
  then id (write the ordering the way a user would; see JC-016 if you need
  to sort, and file a request if it's costly);
- prints a final summary (open/done counts, overdue relative to a fixed
  "today" date).

## Rules

- **Don't add language features.** File `control/requests/0NN-<slug>.md`
  (next free number) for anything awkward or missing, with the code wanted,
  code written, line counts, and that `todo` hit it.
- Compute `expected.stdout` independently with a short `python3` script and
  confirm `ouro run` matches byte for byte; paste the script into your
  Result (don't commit it).
- Must pass the examples harness and the dogfood budget test (one
  `dogfood_budget.json` entry per file; aim for 0 cascades).
- `README.md`: what it does, language parts exercised, what was awkward.
- Before `IMPLEMENTER DONE`: `git status` clean, every file in your Result
  committed.

Done when the examples and dogfood tests pass with `todo` included and the
standard "Done means" holds.

## Result
Added `examples/todo/` (`main.ouro`, `stack.ouro`, `todo.ouro`, `table.ouro`,
`expected.stdout`, `README.md`), four entries in
`editors/nvim/test/dogfood_budget.json` (all 0 cascades; max diagnostics
4/3/2/6), and `control/requests/043-todo-sort-and-computed-width.md`.

See it work: `ouro run examples/todo/main.ouro`. `cargo test`, clippy and
`cargo fmt --check` are clean; the examples and dogfood tests pass with `todo`.

Judgment calls: `apply` dispatch lives in `main.ouro` (the `todo` and `table`
modules would otherwise import each other); empty command is reported as
"empty command" via a `[""]` pattern. Only `docs/guide.md` was used; it was
sufficient (`decisions.md` not consulted). Awkward points (sort by key,
computed format width, indexing with a default) are in request 043 and the
README. No language features were added.

Independent check script (not committed); `python3 check.py > expected.stdout`
from the repo root matches `ouro run` byte for byte:

```python
import re, datetime as dt
CMDS = re.findall(r'^    "(.*)",$', open("examples/todo/main.ouro").read().split("COMMANDS = [")[1].split("]\n")[0], re.M)
DAYS = ["Mon","Tue","Wed","Thu","Fri","Sat","Sun"]
tasks, nxt, hist = [], 1, []
out = []
def date(s):
    if not re.fullmatch(r"-?\d+-\d+-\d+", s) and not re.fullmatch(r"\d+-\d+-\d+", s):
        return None
    y, m, d = map(int, s.split("-"))
    try: return dt.date(y, m, d)
    except ValueError: return None
def table(ts):
    if not ts: return ["(no tasks)"]
    w = max(len(t["title"]) for t in ts)
    ts = sorted(ts, key=lambda t: (t["due"], t["id"]))
    return [f"{t['id']:>3}  {t['due']}  {DAYS[t['due'].weekday()]}  {t['pri']:<6}  {t['title']:<{w}}  [{'x' if t['done'] else ' '}]" for t in ts]
for n, text in enumerate(CMDS, 1):
    out.append(f"[{n}] {text}".strip())
    def err(m): out.append(f"    error: command {n}: {m}")
    w = text.strip().split(" ")
    res = None
    if w[0] == "add" and len(w) >= 4:
        d = date(w[1])
        if d is None: err(f"bad date '{w[1]}' (want YYYY-MM-DD)"); continue
        if w[2] not in ("high","medium","low"): err(f"bad priority '{w[2]}' (want high, medium or low)"); continue
        hist.append((list(tasks), nxt))
        tasks = tasks + [dict(id=nxt, due=d, pri=w[2], title=" ".join(w[3:]), done=False)]
        out.append(f"    added #{nxt}"); nxt += 1
    elif w[0] == "add": err("add needs a date, a priority and a title")
    elif w[0] == "done" and len(w) >= 2:
        if not re.fullmatch(r"[+-]?\d+", w[1]): err(f"bad id '{w[1]}'"); continue
        i = int(w[1])
        if not any(t["id"] == i for t in tasks): err(f"no task #{i}"); continue
        hist.append((list(tasks), nxt))
        tasks = [dict(t, done=True) if t["id"] == i else t for t in tasks]
        out.append(f"    done #{i}")
    elif w[0] == "done": err("done needs a task id")
    elif w[0] == "rename" and len(w) >= 3:
        if not re.fullmatch(r"[+-]?\d+", w[1]): err(f"bad id '{w[1]}'"); continue
        i = int(w[1])
        if not any(t["id"] == i for t in tasks): err(f"no task #{i}"); continue
        hist.append((list(tasks), nxt))
        tasks = [dict(t, title=" ".join(w[2:])) if t["id"] == i else t for t in tasks]
        out.append(f"    renamed #{i}")
    elif w[0] == "rename": err("rename needs a task id and a new title")
    elif w == ["undo"]:
        if not hist: err("nothing to undo"); continue
        tasks, nxt = hist.pop(); out.append("    undone")
    elif w == ["list"]: out += ["    " + l for l in table(tasks)]
    elif w[0] == "list" and len(w) == 3 and w[1] == "due-before":
        d = date(w[2])
        if d is None: err(f"bad date '{w[2]}' (want YYYY-MM-DD)"); continue
        out += ["    " + l for l in table([t for t in tasks if t["due"] < d])]
    elif w[0] == "list" and len(w) == 3 and w[1] == "priority":
        if w[2] not in ("high","medium","low"): err(f"bad priority '{w[2]}' (want high, medium or low)"); continue
        out += ["    " + l for l in table([t for t in tasks if t["pri"] == w[2]])]
    elif w[0] == "list": err("list takes nothing, 'due-before DATE' or 'priority LEVEL'")
    elif w == [""]: err("empty command")
    else: err(f"unknown command '{w[0]}'")
today = dt.date(2026, 12, 4)
done = sum(t["done"] for t in tasks)
out += ["--- summary ---", f"open: {len(tasks)-done}", f"done: {done}",
        f"overdue on {today}: {sum(1 for t in tasks if not t['done'] and t['due'] < today)}",
        f"undo steps left: {len(hist)}"]
print("\n".join(out))
```
