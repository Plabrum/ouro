# 035: `examples/parse` — parse and evaluate expressions from text

Write a new example app the way a real user would: start from the problem.
Read `control/IMPLEMENTER.md`, skim `examples/calc/` (it builds syntax trees
in code because text parsing didn't exist then; JC-010) and
`examples/report/` (layout, README style), and the "Decided overnight"
section of `docs/decisions.md` plus `docs/judgment-calls.md` so you know
what exists and what was deliberately left out.

## The program

A small calculator that reads source lines embedded in the program (no file
I/O), e.g.

```
let x = 4
let y = x * (3 + 2)
y - 7 / 2
2 ^ 10
1 / (x - 4)
3 + * 4
z + 1
```

It tokenizes each line (`chars`), parses with a recursive-descent parser
into an enum syntax tree (precedence: `^` right-associative above `* / %`
above `+ -`; unary minus; parentheses), evaluates with `let` bindings
carried from line to line, and prints for each line either the result or a
one-line error with the column (`error at col 5: expected a number, found '*'`),
covering: unexpected character, unexpected end, unbalanced parenthesis,
unknown variable, division by zero, overflow (`checked_*`). Errors are
values (`Result`/`except`), never traps. Also print each successfully parsed
expression back fully parenthesized, e.g. `(y - (7 / 2))`, to prove the
precedence. Integers only (`//`-style division, Python semantics for
negatives — say which in the README).

Split into modules if that's what you'd naturally do (e.g. `lexer`,
`parser`, `eval`).

## Rules

- **Don't add language features.** If something is awkward or missing,
  write the workaround a user would write AND file
  `control/requests/036-<slug>.md` (next free numbers: check the directory)
  with the code you wanted, what you wrote, line counts, and that `parse`
  hit it. Leave tiering to the controller.
- Compute `expected.stdout` independently with a short `python3` script (a
  separate tiny parser is fine) and confirm `ouro run` matches byte for
  byte; paste the script into your Result (don't commit it).
- Must pass the examples harness (run vs `expected.stdout`, no warnings,
  `fmt --check`, tree-sitter parse) and the editor dogfood budget test (add
  an entry to `editors/nvim/test/dogfood_budget.json` for each new file;
  aim for 0 cascades; if you can't, say why in the Result).
- `README.md`: what it does, which language parts it exercises, what was
  awkward.

Done when the examples and dogfood tests pass with `parse` included and the
standard "Done means" holds.

## Result

Added `examples/parse/` (`syntax`, `lexer`, `parser`, `evaluator`, `main`
`.ouro`, `README.md`, `expected.stdout`): tokenizes, parses (recursive
descent, `^` right-assoc above unary minus above `* / %` above `+ -`),
evaluates with `let` bindings carried across lines, and prints each line's
parenthesized tree and result or `error at col N: ...`. 36 embedded lines
cover every error kind. No language features were added.

See it: `ouro run examples/parse/main.ouro`. `cargo test`, clippy and
`cargo fmt --check` are clean; the examples and dogfood tests pass with
`parse` included. Dogfood: 0 cascades in all five files (one cascade in
`parser.ouro` on `case [` was avoided by splitting the list match from the
token match). Budgets in `dogfood_budget.json` use the measured
`max_diagnostics` (2 to 5).

Judgment calls: `/` is floor division and `%` follows the divisor's sign
(Python); `^` with a negative exponent is an error ("negative exponent")
rather than a trap; overflowing literals are reported as overflow at their
column; the output echoes each source line (`> line`) before its result;
`b == -1` in `%` is answered as 0 to avoid an overflow trap on the minimum
int. Filed `control/requests/036-variant-test-expression.md`.

`expected.stdout` was computed by this script (not committed), run as
`python3 -I ref.py examples/parse/main.ouro`; `ouro run` matched it byte for
byte. It is an independent regex tokenizer and precedence-climbing parser
that reads the `LINES` list from `main.ouro`:

```python
import re, sys
LO, HI = -2**63, 2**63 - 1
class E(Exception):
    def __init__(s, col, msg): s.col, s.msg = col, msg
src = open(sys.argv[1]).read()
lines = re.findall(r'^    "(.*)",$', src.split("LINES = [")[1].split("\n]")[0], re.M)
def lex(line):
    out, i = [], 0
    while i < len(line):
        c = line[i]
        if c == " ": i += 1
        elif c.isdigit():
            j = i
            while j < len(line) and line[j].isdigit(): j += 1
            n = int(line[i:j])
            if n > HI: raise E(i+1, f"overflow: {line[i:j]} is too large")
            out.append(("num", n, i+1)); i = j
        elif c.isalpha() or c == "_":
            j = i
            while j < len(line) and (line[j].isalnum() or line[j] == "_"): j += 1
            out.append(("name", line[i:j], i+1)); i = j
        elif c in "+-*/%^()=": out.append(("sym", c, i+1)); i += 1
        else: raise E(i+1, f"unexpected character '{c}'")
    out.append(("end", None, len(line)+1)); return out
def d(t): return "end of line" if t[0]=="end" else f"'{t[1]}'"
class P:
    def __init__(s, t): s.t, s.i = t, 0
    def peek(s): return s.t[s.i]
    def sym(s, *ops):
        t = s.peek(); return t[1] if t[0]=="sym" and t[1] in ops else None
    def sum(s):
        l = s.term()
        while (o := s.sym("+","-")):
            c = s.peek()[2]; s.i += 1; l = (o, l, s.term(), c)
        return l
    def term(s):
        l = s.unary()
        while (o := s.sym("*","/","%")):
            c = s.peek()[2]; s.i += 1; l = (o, l, s.unary(), c)
        return l
    def unary(s):
        if s.sym("-"):
            c = s.peek()[2]; s.i += 1; return ("neg", s.unary(), c)
        return s.power()
    def power(s):
        b = s.atom()
        if s.sym("^"):
            c = s.peek()[2]; s.i += 1; return ("^", b, s.unary(), c)
        return b
    def atom(s):
        t = s.peek()
        if t[0] == "num": s.i += 1; return ("num", t[1])
        if t[0] == "name": s.i += 1; return ("var", t[1], t[2])
        if t[0] == "end": raise E(t[2], "unexpected end of line")
        if t[1] == "(":
            s.i += 1; e = s.sum(); n = s.peek()
            if n[0]=="sym" and n[1]==")": s.i += 1; return e
            if n[0]=="end": raise E(t[2], "unbalanced parenthesis: '(' is never closed")
            raise E(n[2], f"expected ')', found {d(n)}")
        raise E(t[2], f"expected a number, found '{t[1]}'")
    def expr(s):
        e = s.sum(); n = s.peek()
        if n[0]=="end": return e
        if n[0]=="sym" and n[1]==")": raise E(n[2], "unbalanced parenthesis: unexpected ')'")
        raise E(n[2], f"unexpected {d(n)} after the expression")
def stmt(t):
    p = P(t)
    if t[0][0]=="name" and t[0][1]=="let":
        n = t[1]
        if n[0]!="name" or n[1]=="let": raise E(n[2], f"expected a variable name, found {d(n)}")
        q = t[2]
        if not (q[0]=="sym" and q[1]=="="): raise E(q[2], f"expected '=', found {d(q)}")
        p.i = 3; return ("let", n[1], p.expr())
    return ("show", p.expr())
def show(e):
    k = e[0]
    if k=="num": return str(e[1])
    if k=="var": return e[1]
    if k=="neg": return f"(-{show(e[1])})"
    return f"({show(e[1])} {k} {show(e[2])})"
OV = "overflow: the result doesn't fit in 64 bits"
def ck(v, c):
    if not LO <= v <= HI: raise E(c, OV)
    return v
def ev(e, env):
    k = e[0]
    if k=="num": return e[1]
    if k=="var":
        if e[1] not in env: raise E(e[2], f"unknown variable '{e[1]}'")
        return env[e[1]]
    if k=="neg": return ck(-ev(e[1], env), e[2])
    a = ev(e[1], env); b = ev(e[2], env); c = e[3]
    if k=="+": return ck(a+b, c)
    if k=="-": return ck(a-b, c)
    if k=="*": return ck(a*b, c)
    if k in "/%":
        if b == 0: raise E(c, "division by zero")
        return ck(a//b, c) if k=="/" else a % b
    if b < 0: raise E(c, "negative exponent")
    return ck(a**b, c) if b < 200 else ck(a**b if abs(a) < 2 else 2**70, c)
env = {}
for line in lines:
    print(f"> {line}")
    try:
        s = stmt(lex(line))
        v = ev(s[-1], env)
        if s[0]=="let": print(f"  {s[1]} <- {show(s[2])} = {v}"); env[s[1]] = v
        else: print(f"  {show(s[1])} = {v}")
    except E as x:
        print(f"  error at col {x.col}: {x.msg}")
```

## Notes for controller

- Request 036 (variant test expression; `checked_mod`/`checked_pow`) filed.
- An unclosed `case [` before a nested `match` still cascades in the editor
  ("unknown name" for the pattern variables below); worked around, not
  fixed (cf. requests 026, 028).
