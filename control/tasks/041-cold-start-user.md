# 041: Cold-start user test

Read `control/IMPLEMENTER.md`. Your job is to be a **new Ouro user** who
knows Python well. You may read `docs/design.md`, `docs/decisions.md`,
`docs/v0.md`, `docs/v1.md` and run `ouro --help` / `ouro <cmd> --help`.
**Do not read `examples/`, `tests/` or `compiler/`** — the point is to see
what a user who only has the docs and the compiler's messages runs into.

Write three small programs under `scratch/041/` (not committed), one at a
time, the way you'd naturally write them in Python first:

1. **word stats**: given a paragraph in a string constant, print the word
   count, the longest word, and each word that appears more than once with
   its count (any order you can manage; note what you had to do);
2. **temperature table**: a Celsius → Fahrenheit table from -40 to 100 in
   steps of 10, aligned, with one decimal place;
3. **a bank account**: a record with an owner and a balance in cents, an
   enum of transactions (deposit, withdraw, fee), applying a list of them
   with overdraft rejected as an error value, printing a statement.

For **every** `ouro check`/`run` error you hit, record in a log: what you
wrote, the message (verbatim, trimmed), whether it told you what to do,
and how many tries it took to fix. Also record every time the docs didn't
answer a question you had (what you looked for, where you looked).

Deliverable: commit **only** `control/tasks/041-cold-start-user.md` with
a Result containing:

- the three final programs (in code blocks) and whether each runs;
- the error log as a table: message → helped? (yes / partly / no) →
  tries → what a better message would say;
- the docs-gap list;
- your top 5 frictions, ranked.

Don't change the compiler or docs. Before `IMPLEMENTER DONE`: `git status`
clean apart from `scratch/` (add `scratch/` to nothing; just don't commit
it).

Done when the Result has all four parts.

## Result

Built `ouro` from this branch (release) and wrote each program the way I'd
write it in Python first. Read only `docs/design.md`, `decisions.md`, `v0.md`,
`v1.md` and the `--help` output. All three programs end up checking and
running correctly.

### 1. Final programs

**Word stats** (runs; prints `words: 17`, `longest: quick`, `the: 4`, `fox: 2`, `dog: 2`).
Ties for longest go to the first word. No dict or `for`, so counting is
`len([x for x in words if x == w])` and "each repeated word once" is a
recursive walk with a `seen` list (O(n^2), fine here).

```python
TEXT = "the quick brown fox jumps over the lazy dog and the dog barks back at the fox"

def count(words: list[str], w: str) -> int:
    return len([x for x in words if x == w])

def longest(words: list[str], best: str) -> str:
    match words:
        case []:
            return best
        case [first, *rest]:
            return longest(rest, first if len(first) > len(best) else best)

def report(words: list[str], seen: list[str]) -> None:
    match words:
        case []:
            return
        case [w, *rest]:
            if w not in seen and count(words, w) > 1:
                print(f"{w}: {count(words, w)}")
            report(rest, seen + [w])

def main() -> None:
    words = split(TEXT, " ")
    print(f"words: {len(words)}")
    print(f"longest: {longest(words, '')}")
    report(words, [])
```

**Temperature table** (runs; 15 aligned rows, `-40 -> -40.0` … `100 -> 212.0`).

```python
def row(c: int) -> str:
    f = float(c) * 9.0 / 5.0 + 32.0
    return f"{c:>4} {f:>7.1f}"

def main() -> None:
    print("   C       F")
    print(join([row(i * 10 - 40) for i in range(15)], "\n"))
```

**Bank account** (runs; deposit, rejected overdraft, fee, final withdraw to 0).

```python
record Account:
    owner: str
    balance: int

enum Txn:
    Deposit(cents: int)
    Withdraw(cents: int)
    Fee(cents: int)

def apply(acct: Account, t: Txn) -> Result[Account, str]:
    match t:
        case Deposit(cents):
            return Ok(replace(acct, balance=acct.balance + cents))
        case Withdraw(cents):
            if cents > acct.balance:
                return Err(f"overdraft: need {cents}, have {acct.balance}")
            return Ok(replace(acct, balance=acct.balance - cents))
        case Fee(cents):
            if cents > acct.balance:
                return Err(f"overdraft: fee {cents}, have {acct.balance}")
            return Ok(replace(acct, balance=acct.balance - cents))

def describe(t: Txn) -> str:
    match t:
        case Deposit(cents):
            return f"deposit  {cents}"
        case Withdraw(cents):
            return f"withdraw {cents}"
        case Fee(cents):
            return f"fee      {cents}"

def run(acct: Account, txns: list[Txn]) -> None:
    match txns:
        case []:
            print(f"final balance: {acct.balance}")
        case [t, *rest]:
            match apply(acct, t):
                case Ok(next_acct):
                    print(f"{describe(t)} -> {next_acct.balance}")
                    return run(next_acct, rest)
                case Err(msg):
                    print(f"{describe(t)} REJECTED: {msg}")
                    return run(acct, rest)

def main() -> None:
    acct = Account(owner="ann", balance=1000)
    print(f"statement for {acct.owner}")
    run(acct, [Txn.Deposit(500), Txn.Withdraw(2000), Txn.Fee(25), Txn.Withdraw(1475)])
```

### 2. Error log

Every `check` run is one "try". Messages trimmed.

| What I wrote | Message | Helped? | Tries | A better message would say |
|---|---|---|---|---|
| `TEXT.split(" ")` | `a \`str\` has no method \`split\`` | partly: said no, not what to do | 2 (found `split(s, sep)` in decisions.md, not from the message) | "…no methods; text functions are free functions: `split(s, sep)`" |
| `max(words, key=len)` | `\`max(...)\` doesn't take keyword arguments` | partly | 1 (rewrote as recursion) | "`max` takes no `key=`; fold with a recursive function" |
| same line, `key=len` | `\`len\` is a built-in function; call it with \`len(...)\`` + note "functions can't be used as values yet" | yes (the note is the useful part), but the headline reads like I misspelled a call | 1 | lead with "functions can't be used as values yet" |
| `counts = {}` | `expected an expression, found \`{\`` | no: dicts/sets don't exist, message implies a typo | 1 (switched to lists) | "Ouro has no dict literals; use a list of records or tuples" |
| `for w in words:` | `\`for\` loops don't exist in Ouro; use recursion (a self call in \`return\` position compiles to a loop)` | yes, but only half: doesn't mention comprehensions, which is what I needed for the temperature table | 1 each (hit it 3 times: words, `counts.items()`, temps) | add "…or a list comprehension `[f(x) for x in xs]` to build a list" |
| f-string `{longest(words, "")}` | `a string inside an f-string \`{}\` can't use the same quote as the f-string; use \`''\`` | yes | 1 | already good |
| `c * 9 / 5` with `c: int` | `\`/\` is float division and doesn't work on \`int\`` + note `use // … or convert both sides with float(...)` | yes | 1 (but the first fix was only partly right, see next row) | already good; could show `float(c) * 9.0 / 5.0` |
| `float(c) * 9 / 5 + 32` | (not run alone; I wrote `9.0`/`5.0`/`32.0` at once from the note) | n/a | n/a | n/a |
| `"\n".join(xs)` | `a \`str\` has no method \`join\`` | partly, same as `split`; I only knew the free-function spelling by guessing `join(xs, sep)`, which worked | 1 | "use `join(xs, sep)`" |
| `range(-40, 101, 10)` | `\`range(...)\` takes one or two arguments…` + note "a step isn't supported; build the list with a comprehension, as in `[i * 2 for i in range(n)]`" | yes, with a worked example | 1 | already good |

Everything else (records, enum, `match` on `Result`, `replace`, `not in`,
`f"{c:>4}"`, `f"{f:>7.1f}"`, tail-recursive `return run(...)`) passed first time.
The bank program needed zero compiler errors.

Also noticed (not errors): `ouro check` accepted `join(...)` and `ouro run`
ran in about 1 s each after the first build, which is pleasant. The per-command
`--help` prints the same global usage, no per-command help.

### 3. Docs gaps

Things I looked for and the docs didn't answer:

1. **What's in the standard library / built-ins?** There is no list. I learned
   `split`, `chars`, `parse_int`, `range`, `len`, `sum` from scattered
   "Decided overnight" bullets at the bottom of `decisions.md`; `join` I found
   only by guessing (it works but I saw no doc for it). Looked in: design.md,
   v0.md, v1.md, decisions.md.
2. **How to do string work without methods.** Python users reach for
   `s.split()`, `s.join()`, `s.lower()`. Nowhere says "Ouro has free functions,
   not str methods". I did not find `lower`, `strip`, `upper` in docs at all.
3. **Is there any map/dict/set?** Docs list only `list` and `tuple`. A Python
   user's first instinct for word counting is a dict. Nothing says it's absent
   or what to use instead.
4. **How to iterate / print a list.** "Iteration is recursion plus list
   comprehensions", but nothing shows how to *print each element* (comprehension
   builds a list, `print` takes one value). I ended up with `join` or recursion.
5. **How to run a program.** `v0.md` says "one documented command" but no doc
   gives it; I got `ouro run file.ouro` from `ouro --help`. No README quick-start
   in the docs I'm allowed to read; no `main` requirement stated outside
   "Decided overnight".
6. **`ouro <cmd> --help`** gives the global usage, nothing per-command.
7. **Max/min/longest, sorting.** Decisions mention `max`/`min` returning
   `T | None`, but not their signatures, and no `sort`/`sorted` is mentioned.
8. **Money/decimal formatting.** The bank task naturally wants `$12.34`; docs
   don't say how to format cents (int `//` and `%` work, but no guidance) nor
   what format specs exist (JC-002 is in a separate file I wasn't pointed at).
9. **Record/enum syntax lives only in decisions.md** (a decision log, not a
   tutorial). I had to infer that `case Deposit(cents):` binds positionally
   while record patterns need names. It worked, but nothing says positional
   payload patterns are allowed in my exact form until I read "Calls and construction".
10. **Where `Ok`/`Err`/`Result` come from** (in scope everywhere, per one
    bullet) and that `match apply(...)` is the way to consume one (the
    `except` shorthand is documented but I didn't know if it was implemented).

### 4. Top 5 frictions, ranked

1. **No discoverable list of built-ins; method-style calls fail with
   "has no method X" and no pointer.** Every Python user will type
   `s.split()`/`.join()`. The error should name the free function.
   (`split`, `join` rows, docs gaps 1-2.)
2. **No dict/map and no hint when you try one.** `{}` yields a generic syntax
   error. For word counting this is the central missing piece, and the
   resulting O(n^2) recursion is the "note what you had to do" for task 1.
3. **No `for`, and the message doesn't mention comprehensions.** Fine as a
   design choice, but "use recursion" is heavier advice than "build a list with
   a comprehension" when the loop was only producing output. Printing a list
   element by element has no obvious idiom (gap 4).
4. **Functions are not values (`key=len`) and the headline error looks like a
   call-syntax mistake.** The helpful part is the note; swap the order.
5. **Docs are a design log, not a user guide.** Getting started (command to run,
   `main` requirement, syntax overview, built-ins) requires reading `decisions.md`
   end to end, including an appended "Decided overnight" list.

## Notes for controller

- `ouro <cmd> --help` is identical for every command.
- `ouro check` and `run` showed no rustc leakage in any error I hit.
