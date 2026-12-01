# 045: Cold-start user test, round 2 (with the guide)

Read `control/IMPLEMENTER.md`. You are a **new Ouro user** who knows
Python well. You may read **`docs/guide.md`** (the user guide) and run
`ouro --help` / `ouro <cmd> --help`. You may consult the design docs
(`docs/design.md`, `decisions.md`, `v0.md`, `v1.md`) only when the guide
doesn't answer a question, and every time you do, log it as a guide gap.
**Do not read `examples/`, `tests/`, `compiler/` or `control/`** (except
this file and IMPLEMENTER.md).

Write three small programs under `scratch/045/` (not committed), one at a
time, the way you'd naturally write them in Python first:

1. **inventory**: a list of items (name, quantity, unit price in cents);
   apply a list of stock movements (receive, ship, adjust) where shipping
   more than is in stock is an error value; print the final stock table
   and the total value, formatted as dollars;
2. **text wrap**: wrap a paragraph (string constant) to 40 columns at word
   boundaries and print it, then the same paragraph right-aligned;
3. **date diary**: a list of (date, note) entries; print them grouped by
   weekday name in Monday→Sunday order, skipping invalid dates with a
   message.

For **every** `ouro check`/`run` error you hit, record: what you wrote,
the message (verbatim, trimmed), whether it told you what to do, tries to
fix. Also record every question the guide didn't answer.

Deliverable: commit **only** `control/tasks/045-cold-start-user-2.md` with
a Result containing:

- the three final programs (code blocks) and whether each runs;
- the error log table: message → helped? (yes / partly / no) → tries →
  what a better message would say;
- guide gaps (what you looked for, where you ended up finding it, if at
  all);
- your top 5 frictions, ranked;
- one paragraph comparing against the 041 baseline is **not** your job
  (don't read 041); just report.

Don't change the compiler or docs. Before `IMPLEMENTER DONE`: `git status`
clean apart from `scratch/`.

Done when the Result has all parts.

## Result

Environment: built `target/release/ouro` from this branch; read only `docs/guide.md` and `--help`. No design docs consulted.

## Programs

All three run and print what I expected. Sources are in `scratch/045/` (uncommitted).

### 1. inventory: runs (checked, output verified)

```ouro
record Item:
    name: str
    qty: int
    price: int

enum Move:
    Receive(name: str, qty: int)
    Ship(name: str, qty: int)
    Adjust(name: str, qty: int)

def apply_one(items: list[Item], m: Move) -> Result[list[Item], str]:
    match m:
        case Receive(n, q):
            return Ok(update(items, n, q))
        case Adjust(n, q):
            return Ok([replace(i, qty=q) if i.name == n else i for i in items])
        case Ship(n, q):
            have = sum([i.qty for i in items if i.name == n])
            if have < q:
                return Err(f"cannot ship {q} {n}: only {have}")
            return Ok(update(items, n, -q))

def update(items: list[Item], n: str, d: int) -> list[Item]:
    return [replace(i, qty=i.qty + d) if i.name == n else i for i in items]

def apply_all(items: list[Item], ms: list[Move]) -> Result[list[Item], str]:
    match ms:
        case []:
            return Ok(items)
        case [m, *rest]:
            nxt = apply_one(items, m) except e:
                return Err(e)
            return apply_all(nxt, rest)

def dollars(cents: int) -> str:
    return f"${cents // 100:,}.{cents % 100:02}"

def total(items: list[Item]) -> int:
    return sum([i.qty * i.price for i in items])

def show(items: list[Item]) -> None:
    print(join([f"{i.name:<10}{i.qty:>5}{dollars(i.price):>10}" for i in items], "\n"))
    print(f"total {dollars(total(items))}")

def main() -> None:
    items = [Item(name="widget", qty=10, price=250), Item(name="gadget", qty=3, price=1999)]
    good = [Move.Receive("widget", 5), Move.Ship("gadget", 2), Move.Adjust("widget", 12)]
    bad = [Move.Ship("gadget", 9)]
    match apply_all(items, good):
        case Ok(r):
            show(r)
        case Err(e):
            print(e)
    match apply_all(items, bad):
        case Ok(r):
            show(r)
        case Err(e):
            print(e)
```

Output: two table rows, `total $49.99`, then `cannot ship 9 gadget: only 3`.

### 2. text wrap: runs

```ouro
TEXT = "The quick brown fox jumps over the lazy dog while the cat watches from the fence and wonders why anybody would run so fast."

def wrap(words: list[str], width: int, cur: str, done: list[str]) -> list[str]:
    match words:
        case []:
            return done + [cur] if cur != "" else done
        case [w, *rest]:
            if cur == "":
                return wrap(rest, width, w, done)
            if len(cur) + 1 + len(w) <= width:
                return wrap(rest, width, cur + " " + w, done)
            return wrap(rest, width, w, done + [cur])

def main() -> None:
    lines = wrap(split(TEXT, " "), 40, "", [])
    print(join(lines, "\n"))
    print("-" * 40)
    print(join([" " * (40 - len(l)) + l for l in lines], "\n"))
```

Output: four lines of at most 40 columns, then the same four right-aligned.

### 3. date diary: runs

```ouro
record Entry:
    date: Date
    note: str

type Raw = tuple[int, int, int, str]

def day_name(i: int) -> str:
    names = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"]
    name = names[i] except:
        return "?"
    return name

def make(r: Raw) -> Entry | None:
    match r:
        case (y, m, d, note):
            dt = Date.of(y, m, d) except:
                return None
            return Entry(date=dt, note=note)

def problem(r: Raw) -> str | None:
    match r:
        case (y, m, d, _):
            if Date.of(y, m, d) is None:
                return f"skipping {y}-{m}-{d}: not a valid date"
            return None

def section(entries: list[Entry], wd: int) -> str | None:
    mine = [f"  {e.date}  {e.note}" for e in entries if e.date.weekday == wd]
    if len(mine) == 0:
        return None
    return join([day_name(wd)] + mine, "\n")

def main() -> None:
    raw = [(2026, 3, 2, "dentist"), (2026, 2, 30, "party"), (2026, 3, 4, "lunch"), (2026, 3, 9, "standup"), (2026, 3, 8, "hike")]
    msgs = [p for p in [problem(r) for r in raw] if p is not None]
    print(join(msgs, "\n"))
    good = [e for e in [make(r) for r in raw] if e is not None]
    print(join([s for s in [section(good, wd) for wd in range(7)] if s is not None], "\n"))
```

Output: `skipping 2026-2-30: not a valid date`, then Monday/Wednesday/Sunday groups in that order.

## Error log

Four distinct diagnostics across the three programs (the `for` error hit twice in one file, and diary.ouro hit three at once on its first check). Three were my Python habits and one was a plain typo.

| # | What I wrote | Message (trimmed) | Helped? | Tries | A better message |
|---|---|---|---|---|---|
| 1 | `for i in items:` as a loop with an early `return Err(...)` inside (twice, in two functions) | `` `for` loops don't exist in Ouro; use recursion (...), or a list comprehension `[f(x) for x in xs]` to build a list `` | yes | 1 | Fine for a first nudge. It doesn't cover "search for a failure and return early", which is what I wanted. A hint like "to test whether any element qualifies, compute with a comprehension, e.g. `sum([...])` or `len([...]) > 0`" would have saved the rewrite. |
| 2 | `return names[i] except:` (I wanted to unwrap an index in the return expression) | `expected the end of the line, found `except`` | no | 1 (I re-read the guide, saw `x = xs[1] except:` is a binding form, rewrote) | "`except` can only follow a binding (`x = expr except: ...`), not appear inside `return`/expressions; bind it first." |
| 3 | `[make(y, m, d, n) for (y, m, d, n) in raw]` (tuple unpacking in a comprehension) | `a comprehension's `for` binds one name; to take a tuple apart, use `match`` | partly | 1 | It points at `match`, but you cannot put a `match` inside a comprehension. Say "pass the tuple to a helper function that does `match t: case (a, b):`" or show the two-line shape. I had to invent the helper-function structure (and a `type Raw = tuple[...]` alias) myself. |
| 4 | `section(good, wd)` before I'd defined it | `unknown name `section`` | yes | 1 | (My own slip; the message was fine.) |

Anything else (`ouro run`, type inference, `Result`/`match`/`except e:`, `replace`, f-string specs, `Date.of`, `.weekday`, module constant `TEXT`) worked first time. I got no type errors at all.

## Guide gaps

- **Top-level constants** (`TEXT = "..."` outside any function). Looked in the guide for module-level bindings; found nothing. I tried it anyway and it worked, but a new user can't tell whether it is allowed, whether it needs a type annotation, or whether it can use function calls. I never found it documented.
- **Early exit from a search** (what I'd do with `for ... return`). The table says "comprehension or tail-recursive function", but nothing shows the "any/exists" idiom (`len([x for x in xs if ...]) > 0` or `sum([...])`). I found my own way.
- **Using a tuple/`match` pattern inside a comprehension.** Guide says tuples match with `case (a, b):` but doesn't show tuple data flowing through comprehensions at all.
- **`except` placement.** Guide shows only `x = e except:` and `return` inside the block. It doesn't say it is statement-level only. Error 2 follows from that.
- **Filtering `T | None` out of a list** (`[e for e in xs if e is not None]`, narrowing in a comprehension). Not mentioned. It worked, but I guessed.
- **Formatting `Date` fields** with zero padding: `{m:02}` on int works, but nothing says a `Date`'s own print form can't take a width. Fine, but I didn't find a way to reformat a date other than printing it.
- No way to **sort** and no guidance on how: "write a small recursive function" is all the guide says. I avoided needing it (the diary groups by weekday so insertion order sufficed), but for a diary one clearly wants entries sorted by date within a day.
- `print` of nothing / empty `join`: my diary prints an empty line if there are no skipped dates. Not a bug, just no guidance on conditional printing.

## Top 5 frictions, ranked

1. **No loops means "early return from inside a scan" needs a rewrite.** The `for` message is good but the replacement idiom (`have = sum([...])`, then `if have < q`) isn't taught.
2. **Tuple unpacking in comprehensions is rejected** and the only fix (a helper with `match`) forces extra functions and type aliases for what Python does in one line. Message points the right way but not at the working shape.
3. **`except` restricted to a binding statement** with a message ("expected the end of the line") that doesn't mention it at all. Python users will try `return xs[i] except: ...`.
4. **No sort, no `any`/`all`, no `abs`, no string padding/`rjust`**: I used `" " * (40 - len(l)) + l` for right-align (an f-string `{l:>40}` would have been better, I only thought of it afterwards). The guide lists these as missing but doesn't say what to do for sorting, which a diary naturally needs.
5. **Undocumented top-level constants** and the fact that optional filtering in comprehensions works. The guide should state both, so you know they're intended and not accidents.

## Notes for controller

- Nothing was changed in the compiler or docs.
- Possible follow-up: improve message #2 (`except` outside a binding) and #3 (suggest the helper-with-`match` shape).
