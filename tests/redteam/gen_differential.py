#!/usr/bin/env python3
"""Differential red-team generator (task 050).

Generates random programs over the subset shared by Ouro and Python, as a
pair of files: `<out>/bNN.ouro` and `<out>/bNN.py`. Each file holds a batch of
programs (functions `pK`), so one build covers many programs. Run both and
compare stdout byte for byte (see `run_differential.sh`).

    gen_differential.py SEED OUTDIR [BATCHES] [PER_BATCH]

Programs never trap by construction: plain int arithmetic stays far from
the i64 bounds, and boundary values go through `checked_*`, whose Python
model is below.
"""
import os
import random
import sys

I64_MIN, I64_MAX = -(2**63), 2**63 - 1

OURO_PRELUDE = '''\
record Pt:
    x: int
    y: int


enum Shape:
    Circle(r: int)
    Rect(w: int, h: int)
    Tri(a: int, b: int, c: int)
    Empty


def gcd(a: int, b: int) -> int:
    if b == 0:
        return a
    return gcd(b, a % b)


def digsum(n: int, acc: int) -> int:
    if n == 0:
        return acc
    return digsum(n // 10, acc + n % 10)


def collatz(n: int, steps: int) -> int:
    if n == 1:
        return steps
    return collatz(n // 2 if n % 2 == 0 else 3 * n + 1, steps + 1)


def count(n: int, acc: int) -> int:
    if n == 0:
        return acc
    return count(n - 1, acc + n % 7)


def fibmod(n: int, a: int, b: int, m: int) -> int:
    if n == 0:
        return a
    return fibmod(n - 1, b, (a + b) % m, m)


def area(s: Shape) -> int:
    match s:
        case Circle(r):
            return 3 * r * r
        case Rect(w, h):
            return w * h
        case Tri(a, b, c):
            return a + b + c
        case Empty:
            return 0


def opt(label: str, r: int | None) -> None:
    print(label, r)


def first_gt(w: tuple[int, int], k: int) -> bool:
    match w:
        case (a, _):
            return a > k


'''

PY_PRELUDE = '''\
from datetime import date

I64_MIN, I64_MAX = -(2**63), 2**63 - 1


class Pt:
    def __init__(self, x, y):
        self.x = x
        self.y = y


def replace_pt(p, x=None, y=None):
    return Pt(p.x if x is None else x, p.y if y is None else y)


def _rng(v):
    return v if I64_MIN <= v <= I64_MAX else None


def checked_add(a, b):
    return _rng(a + b)


def checked_sub(a, b):
    return _rng(a - b)


def checked_mul(a, b):
    return _rng(a * b)


def checked_div(a, b):
    return None if b == 0 else _rng(a // b)


def checked_mod(a, b):
    return None if b == 0 else _rng(a % b)


def checked_pow(a, b):
    if b < 0:
        return None
    if abs(a) > 1 and b > 70:
        return None
    return _rng(a**b)


def idx(xs, i):
    return xs[i] if 0 <= i < len(xs) else None


def lmax(xs):
    return max(xs) if xs else None


def lmin(xs):
    return min(xs) if xs else None


def mk_date(y, m, d):
    try:
        return date(y, m, d)
    except ValueError:
        return None


def gcd(a, b):
    while b != 0:
        a, b = b, a % b
    return a


def digsum(n, acc):
    while n != 0:
        n, acc = n // 10, acc + n % 10
    return acc


def collatz(n, steps):
    while n != 1:
        n, steps = (n // 2 if n % 2 == 0 else 3 * n + 1), steps + 1
    return steps


def count(n, acc):
    while n != 0:
        n, acc = n - 1, acc + n % 7
    return acc


def fibmod(n, a, b, m):
    while n != 0:
        n, a, b = n - 1, b, (a + b) % m
    return a


def area(s):
    match s:
        case ("Circle", r):
            return 3 * r * r
        case ("Rect", w, h):
            return w * h
        case ("Tri", a, b, c):
            return a + b + c
        case ("Empty",):
            return 0


def opt(label, r):
    print(label, r)


def first_gt(w, k):
    match w:
        case (a, _):
            return a > k


'''

BOUNDARY = [I64_MIN, I64_MIN + 1, -1, 0, 1, 2, 3, I64_MAX - 1, I64_MAX,
            3037000499, 3037000500, -3037000500, 2**32, -(2**32), 2**62, -(2**62),
            10, -10, 7, 255, 1000000007]


def lit(n):
    """int literal, same spelling in both languages (MIN needs an expression)."""
    if n == I64_MIN:
        return "(-9223372036854775807 - 1)"
    return f"({n})" if n < 0 else str(n)


class G:
    def __init__(self, seed):
        self.r = random.Random(seed)

    def small(self, lim=60):
        return self.r.randint(-lim, lim)

    def bigint(self):
        k = self.r.random()
        if k < 0.45:
            return self.r.choice(BOUNDARY)
        if k < 0.7:
            return self.r.randint(-(2**63), 2**63 - 1)
        if k < 0.85:
            return self.r.randint(-(2**31), 2**31)
        return self.small(20)

    def iexpr(self, vars_, depth):
        r = self.r
        if depth == 0 or r.random() < 0.25:
            if vars_ and r.random() < 0.6:
                return r.choice(vars_)
            return lit(self.small())
        k = r.randrange(9)
        a = self.iexpr(vars_, depth - 1)
        b = self.iexpr(vars_, depth - 1)
        if k == 0:
            return f"({a} + {b})"
        if k == 1:
            return f"({a} - {b})"
        if k == 2:
            return f"({a} * {b})"
        if k == 3:
            return f"({a} // (1 + {b} * {b}))"
        if k == 4:
            return f"({a} % (1 + {b} * {b}))"
        if k == 5:
            return f"(-{a})"
        if k == 6:
            return f"min({a}, {b})"
        if k == 7:
            return f"max({a}, {b})"
        c = self.cond(vars_, depth - 1)
        return f"({a} if {c} else {b})"

    def cond(self, vars_, depth):
        r = self.r
        a = self.iexpr(vars_, max(depth - 1, 0))
        b = self.iexpr(vars_, max(depth - 1, 0))
        c = f"{a} {r.choice(['<', '<=', '>', '>=', '==', '!='])} {b}"
        k = r.random()
        if k < 0.2:
            return f"({c} {r.choice(['and', 'or'])} {self.cond(vars_, 0)})"
        if k < 0.3:
            return f"not ({c})"
        return c

    def text(self, maxlen=8):
        alpha = ["a", "b", "c", " ", ",", ";", "\\t", "-", "é", "日", "x", "  ", "ab"]
        return "".join(self.r.choice(alpha) for _ in range(self.r.randint(0, maxlen)))

    def sep(self):
        return self.r.choice([",", " ", ";", "ab", "a", "é", "--", "\\t", ", "])

    def float_lit(self):
        r = self.r
        k = r.random()
        if k < 0.3:
            v = round(r.uniform(-1000, 1000), r.randint(0, 4))
        elif k < 0.5:
            v = r.randint(-100, 100) + r.choice([0.5, 0.25, 0.125, 0.0, 0.375, 0.05, 0.005])
        elif k < 0.7:
            v = r.uniform(-1, 1) * 10 ** r.randint(-20, 30)
        elif k < 0.8:
            v = r.choice([0.0, -0.0, 0.5, 1.5, 2.5, 0.125, 1e15, 123456789.125, 0.1, 0.7])
        else:
            v = r.random() * 100
        return repr(float(v))


def both(*lines):
    return list(lines), list(lines)


# Each area returns (ouro_lines, python_lines[, (helper_ouro, helper_python)]).

def area_int_arith(g, n):
    names = ["a", "b", "c"]
    o = [f"{nm} = {lit(g.small())}" for nm in names]
    for i in range(g.r.randint(2, 4)):
        e = g.iexpr(names, 3)
        o.append(f"v{i} = {e}")
        o.append(f'print("p{n}", v{i}, v{i} > a + b * c, f"{{v{i}:>9}}|{{v{i}:<7}}|{{v{i}:,}}|{{v{i}:08}}")')
    return o, list(o)


def area_checked(g, n):
    o, p = [], []
    for i in range(g.r.randint(3, 6)):
        a, b = g.bigint(), g.bigint()
        if g.r.random() < 0.3:
            a = g.small(5)
        if g.r.random() < 0.3:
            b = g.r.choice([0, 1, -1, 2, 3, 62, 63, 64, 65])
        f = g.r.choice(["add", "sub", "mul", "div", "mod", "pow"])
        line = f'opt("p{n}.{i}{f}", checked_{f}({lit(a)}, {lit(b)}))'
        o.append(line)
        p.append(line)
    a, b = g.bigint(), g.bigint()
    f1, f2 = g.r.choice(["add", "sub", "mul"]), g.r.choice(["add", "sub", "mul", "div"])
    c = lit(g.small())
    o += [f"x = checked_{f1}({lit(a)}, {lit(b)}) except:",
          f'    print("p{n} miss1")', "    return",
          f"y = checked_{f2}(x, {c}) except:",
          f'    print("p{n} miss2")', "    return",
          f'print("p{n}", x, y)']
    p += [f"x = checked_{f1}({lit(a)}, {lit(b)})",
          "if x is None:", f'    print("p{n} miss1")', "    return",
          f"y = checked_{f2}(x, {c})",
          "if y is None:", f'    print("p{n} miss2")', "    return",
          f'print("p{n}", x, y)']
    return o, p


def area_float(g, n):
    o = []
    specs = [".0f", ".1f", ".2f", ".3f", ".6f", ">12.2f", "<12.3f", ">3.0f", ".15f", ">20.1f"]
    for i in range(g.r.randint(2, 4)):
        sp = g.r.sample(specs, 3)
        o.append(f"f{i} = {g.float_lit()}")
        o.append(f'print("p{n}", f"{{f{i}:{sp[0]}}}|{{f{i}:{sp[1]}}}|{{f{i}:{sp[2]}}}")')
    a, b = g.float_lit(), g.float_lit()
    o.append(f'print("p{n}", f"{{max({a}, {b}):.3f}}|{{min({a}, {b}):.3f}}")')
    o.append(f"s = {a} * 0.5 + {b} / 4.0")
    o.append(f'print("p{n}", f"{{s:.4f}}", s > 0.0, float({lit(g.small(1000))}) + 0.25)')
    return o, list(o)


def area_float_print(g, n):
    o = [f'print("p{n}", {g.float_lit()})' for _ in range(3)]
    o.append(f'print("p{n}", str({g.float_lit()}))')
    return o, list(o)


def area_strings(g, n):
    s, sp = g.text(10), g.sep()
    mul = g.r.randint(-1, 4)
    i = g.r.randint(-1, 5)
    o = [f's = "{s}"', f'sep = "{sp}"', "parts = split(s, sep)",
         f'print("p{n}", len(s), len(parts), len(strip(s)))',
         f'print("p{n}", join(parts, "|"))',
         f'print("p{n}", join(chars(s), "."), len(chars(s)))',
         f'print("p{n}", len(s * {mul}), s * 2 + "!")',
         f'print("p{n}", "a" in parts, "" in parts, "ab" in chars(s))',
         f'print("p{n}", f"[{{s:>12}}][{{strip(s):<8}}]")',
         f"w = parts[{i}] except:", f'    print("p{n} none")', "    return",
         f'print("p{n}", f"<{{w}}>", len(w))']
    p = [f's = "{s}"', f'sep = "{sp}"', "parts = s.split(sep)",
         f'print("p{n}", len(s), len(parts), len(s.strip()))',
         f'print("p{n}", "|".join(parts))',
         f'print("p{n}", ".".join(list(s)), len(list(s)))',
         f'print("p{n}", len(s * {mul}), s * 2 + "!")',
         f'print("p{n}", "a" in parts, "" in parts, "ab" in list(s))',
         f'print("p{n}", f"[{{s:>12}}][{{s.strip():<8}}]")',
         f"w = idx(parts, {i})", "if w is None:", f'    print("p{n} none")', "    return",
         f'print("p{n}", f"<{{w}}>", len(w))']
    return o, p


def area_lists(g, n):
    xs = [g.small(30) for _ in range(g.r.randint(0, 7))]
    xl = "[" + ", ".join(lit(v) for v in xs) + "]"
    th, m = g.small(20), g.r.randint(2, 5)
    common = [
        f'print("p{n}", len(xs), sum(xs), sum([v * v for v in xs if v > {th}]))',
        f'print("p{n}", len([v for v in xs if v % {m} == 0 and v != {th}]))',
        f'print("p{n}", sum([a * b for a in range({g.r.randint(0, 4)}) for b in range(a, {g.r.randint(0, 6)}) if a != b]))',
        f'print("p{n}", len(range({g.small(5)})), sum(range({g.r.randint(0, 50)}, {g.r.randint(0, 80)})))',
        f'print("p{n}", min({lit(g.small())}, {lit(g.small())}), max({lit(g.small())}, {lit(g.small())}))',
    ]
    i = g.r.randint(-2, 8)
    o = [f"xs: list[int] = {xl}"] + common + [
        f'print("p{n}", max(xs), min(xs))',
        f'print("p{n}", max([v + 1 for v in xs if v > {th}]))',
        f'print("p{n}", max(["b", "a", "c"] + [str(v) for v in xs]), min([str(v) for v in xs]))',
        f'print("p{n}", max([float(v) / 4.0 for v in xs]))',
        f"e = xs[{i}] except:", f'    print("p{n} oob")', "    return",
        f'print("p{n}", e, e in xs, (e + 1) in xs, len(xs + xs))']
    p = [f"xs = {xl}"] + common + [
        f'print("p{n}", lmax(xs), lmin(xs))',
        f'print("p{n}", lmax([v + 1 for v in xs if v > {th}]))',
        f'print("p{n}", lmax(["b", "a", "c"] + [str(v) for v in xs]), lmin([str(v) for v in xs]))',
        f'print("p{n}", lmax([float(v) / 4.0 for v in xs]))',
        f"e = idx(xs, {i})", "if e is None:", f'    print("p{n} oob")', "    return",
        f'print("p{n}", e, e in xs, (e + 1) in xs, len(xs + xs))']
    return o, p


def area_tuples(g, n):
    a, b, c = g.small(), g.small(), g.small()
    if g.r.random() < 0.3:
        b = 0
    th = g.small(3)
    pre = [f"t = ({lit(a)}, {lit(b)})",
           f'u = ("k{g.small(3)}", {lit(c)}, {g.float_lit()})',
           "ts = [(i, i * i % 7) for i in range(6)]"]
    body = [
        "match t:", f"    case (x, y) if x > y + {th}:", f'        print("p{n} gt", x - y)',
        "    case (x, 0):", f'        print("p{n} y0", x)',
        "    case (0, y):", f'        print("p{n} x0", y)',
        "    case (x, y):", f'        print("p{n} other", x * y)',
        "match u:", "    case (name, k, f):", f'        print("p{n}", name, k, f"{{f:.2f}}")',
        f'print("p{n}", len([w for w in ts if first_gt(w, {th % 5})]), t == t, t != (3, 4))',
    ]
    return pre + body, list(pre + body)


def area_records(g, n):
    x, y, m, k, cnt = g.small(), g.small(), g.small(5), g.small(5), g.r.randint(0, 6)
    body = [f'print("p{n}", p.x, p.y, q.x, q.y, sum([r.x + r.y for r in ps]), len([r for r in ps if r.y > r.x]))']
    o = [f"p = Pt(x={lit(x)}, y={lit(y)})",
         f"q = replace(p, y=p.y * {lit(m)} + 1)",
         f"ps = [Pt(x=i, y=i * {lit(k)}) for i in range({cnt})]"] + body
    p = [f"p = Pt({lit(x)}, {lit(y)})",
         f"q = replace_pt(p, y=p.y * {lit(m)} + 1)",
         f"ps = [Pt(i, i * {lit(k)}) for i in range({cnt})]"] + body
    return o, p


def shape_expr(g):
    k = g.r.randrange(4)
    if k == 0:
        v = g.r.randint(0, 20)
        return f"Shape.Circle({v})", f'("Circle", {v})'
    if k == 1:
        a, b = g.r.randint(0, 20), g.r.randint(0, 20)
        return f"Shape.Rect(w={a}, h={b})", f'("Rect", {a}, {b})'
    if k == 2:
        a, b, c = (g.r.randint(0, 20) for _ in range(3))
        return f"Shape.Tri({a}, {b}, {c})", f'("Tri", {a}, {b}, {c})'
    return "Shape.Empty", '("Empty",)'


PAT = {  # variant -> (ouro pattern, python pattern, result expr, guard)
    "Circle": ("Circle(r)", '("Circle", r)', "r", "r > 9"),
    "Rect": ("Rect(w, h)", '("Rect", w, h)', "w * 100 + h", "w > h"),
    "Tri": ("Tri(a, b, c)", '("Tri", a, b, c)', "a - c - b", "a + b > c"),
    "Empty": ("Empty", '("Empty",)', "-1", None),
}
ANY = {
    "Circle": ("Circle(_)", '("Circle", _)'),
    "Rect": ("Rect(_, _)", '("Rect", _, _)'),
    "Tri": ("Tri(_, _, _)", '("Tri", _, _, _)'),
}


def area_enums(g, n):
    shapes = [shape_expr(g) for _ in range(g.r.randint(2, 4))]
    o = ["ss = [" + ", ".join(s[0] for s in shapes) + "]"]
    p = ["ss = [" + ", ".join(s[1] for s in shapes) + "]"]
    order = list(PAT)
    g.r.shuffle(order)
    arms, covered = [], set()
    for v in order:
        po, pp, ex, gd = PAT[v]
        if gd and g.r.random() < 0.5 and v not in covered:
            arms.append((f"{po} if {gd}", f"{pp} if {gd}", f"{ex} + 1000"))
        if v in covered:
            continue
        if v != "Empty" and "Empty" not in covered and g.r.random() < 0.25:
            arms.append((f"{ANY[v][0]} | Empty", f'{ANY[v][1]} | ("Empty",)', "7"))
            covered |= {v, "Empty"}
        else:
            arms.append((po, pp, ex))
            covered.add(v)
    fo = [f"def classify{n}(s: Shape) -> int:", "    match s:"]
    fp = [f"def classify{n}(s):", "    match s:"]
    for ao, ap, ex in arms:
        fo += [f"        case {ao}:", f"            return {ex}"]
        fp += [f"        case {ap}:", f"            return {ex}"]
    tail = f'sum([area(s) for s in ss]))'
    bo = f'print("p{n}", join([str(classify{n}(s)) for s in ss], ","), {tail}'
    bp = f'print("p{n}", ",".join([str(classify{n}(s)) for s in ss]), {tail}'
    return o + [bo], p + [bp], (fo, fp)


def area_dates(g, n):
    o, p = [], []
    for i in range(g.r.randint(2, 4)):
        y = g.r.choice([1, 4, 100, 400, 1600, 1900, 2000, 2023, 2024, 2100, 9999, g.r.randint(1, 9999)])
        m = g.r.choice([1, 2, 12, g.r.randint(0, 13)])
        d = g.r.choice([1, 28, 29, 30, 31, g.r.randint(0, 32)])
        o += [f"d{i} = Date.of({y}, {m}, {d})", f'print("p{n}", d{i})', f"if d{i} is not None:",
              f'    print("p{n}", d{i}.weekday, d{i}.year, d{i}.month, d{i}.day, d{i}.weekday < 5)']
        p += [f"d{i} = mk_date({y}, {m}, {d})", f'print("p{n}", d{i})', f"if d{i} is not None:",
              f'    print("p{n}", d{i}.weekday(), d{i}.year, d{i}.month, d{i}.day, d{i}.weekday() < 5)']
    m1, d1, m2, d2 = (g.r.randint(1, 12), g.r.randint(1, 28), g.r.randint(1, 12), g.r.randint(1, 28))
    o += [f"da = Date.of(2020, {m1}, {d1}) except:", "    return",
          f"db = Date.of(2020, {m2}, {d2}) except:", "    return",
          f'print("p{n}", da < db, da == db, da >= db, da)']
    p += [f"da = mk_date(2020, {m1}, {d1})", f"db = mk_date(2020, {m2}, {d2})",
          f'print("p{n}", da < db, da == db, da >= db, da)']
    return o, p


def area_recursion(g, n):
    a, b = g.r.randint(0, 10**9), g.r.randint(0, 10**9)
    return both(
        f'print("p{n}", gcd({a}, {b}), digsum({a * 1000 + b}, 0), collatz({g.r.randint(1, 10**6)}, 0))',
        f'print("p{n}", count({g.r.randint(0, 3_000_000)}, 0), fibmod({g.r.randint(0, 200000)}, 0, 1, {g.r.randint(2, 10**9)}))',
    )


AREAS = [
    ("int_arith", area_int_arith), ("checked", area_checked), ("float_fmt", area_float),
    ("float_print", area_float_print), ("strings", area_strings), ("lists", area_lists),
    ("tuples", area_tuples), ("records", area_records), ("enums", area_enums),
    ("dates", area_dates), ("recursion", area_recursion),
]


def gen_batch(seed, batch_no, per_batch):
    g = G(seed * 1000 + batch_no)
    funcs_o, funcs_p, helpers_o, helpers_p, calls, index = [], [], [], [], [], []
    for k in range(per_batch):
        n = batch_no * per_batch + k
        name, fn = g.r.choice(AREAS)
        res = fn(g, n)
        o, p = res[0], res[1]
        if len(res) == 3:
            helpers_o.append("\n".join(res[2][0]) + "\n\n\n")
            helpers_p.append("\n".join(res[2][1]) + "\n\n\n")
        funcs_o.append(f"def p{n}() -> None:\n" + "\n".join("    " + l for l in o) + "\n\n\n")
        funcs_p.append(f"def p{n}():\n" + "\n".join("    " + l for l in p) + "\n\n\n")
        calls.append(n)
        index.append((n, name))
    mo = "def main() -> None:\n" + "\n".join(f"    p{n}()" for n in calls) + "\n"
    mp = "def main():\n" + "\n".join(f"    p{n}()" for n in calls) + "\n\n\nmain()\n"
    return (OURO_PRELUDE + "".join(helpers_o) + "".join(funcs_o) + mo,
            PY_PRELUDE + "".join(helpers_p) + "".join(funcs_p) + mp, index)


def main():
    seed, out = int(sys.argv[1]), sys.argv[2]
    batches = int(sys.argv[3]) if len(sys.argv) > 3 else 10
    per = int(sys.argv[4]) if len(sys.argv) > 4 else 10
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(out, "index.txt"), "w") as ix:
        for b in range(batches):
            so, sp, index = gen_batch(seed, b, per)
            with open(os.path.join(out, f"b{b:02}.ouro"), "w") as f:
                f.write(so)
            with open(os.path.join(out, f"b{b:02}.py"), "w") as f:
                f.write(sp)
            for n, name in index:
                ix.write(f"b{b:02} p{n} {name}\n")


if __name__ == "__main__":
    main()
