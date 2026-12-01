# 040: `examples/payroll` — a small payroll run

Write a new example app the way a real user would: start from the problem.
Read `control/IMPLEMENTER.md`; skim `examples/orders/` (its `PricingRule`
contract and app-owned catalog) and `examples/ledger/`; read JC-012 in
`docs/judgment-calls.md` (catalogs are per-contract; its revisit trigger
is "a third contract needs a catalog") and the "Decided overnight" section
of `docs/decisions.md` so you know what exists and what was left out.

## The program

A monthly payroll for a handful of employees, data embedded in the program:
salaried (annual salary) and hourly (rate + hours per week, with overtime
above 40 h at 1.5×), each with a start date (some start mid-month: pro-rate
by working days). Amounts are integer cents in a `Cents` newtype that must
never mix with plain `int` (show the compile error you'd get in the
README). Deductions are a **contract** (`DeductionRule`) implemented by a
few rule modules (flat pension %, a tiered tax with brackets, a capped
health contribution), collected into an app-owned catalog; a duplicate rule
id is a typed error. The program prints, for one pay period (pick a real
month; use `Date`):

1. a payslip per employee: gross, each deduction by rule id, net, aligned;
2. totals for the run;
3. the employees who were skipped and why (e.g. start date after the
   period).

Rounding rules for cents must be explicit and stated in the README (e.g.
round half up per deduction).

## Rules

- **Don't add language features.** If something is awkward or missing,
  write the workaround a user would write AND file
  `control/requests/0NN-<slug>.md` (next free number: check the directory)
  with the code you wanted, what you wrote, line counts, and that `payroll`
  hit it. Specifically say whether writing a third catalog by hand was
  costly (that's JC-012's trigger), with line counts.
- Compute `expected.stdout` independently with a short `python3` script and
  confirm `ouro run` matches byte for byte; paste the script into your
  Result (don't commit it).
- Must pass the examples harness and the editor dogfood budget test (add a
  `dogfood_budget.json` entry per file; aim for 0 cascades — task 038 is
  fixing a known `case Ctor(` cascade in parallel, so if that one bites,
  note it and use the measured numbers).
- `README.md`: what it does, which language parts it exercises, what was
  awkward.
- Before `IMPLEMENTER DONE`: `git status` clean, every file in your Result
  committed.

Done when the examples and dogfood tests pass with `payroll` included and
the standard "Done means" holds.

## Result

**What changed.** New `examples/payroll/` (`cents`, `model`, `deductions`, `rules`, `main`, `expected.stdout`, `README.md`): a March 2026 payroll for 8 employees with a `Cents` newtype, a third contract `DeductionRule` (pension, tiered income tax, capped health) with a hand-written catalog, payslips, totals and a skipped list (start after period; nonexistent date 2026-02-30). Rounding (half up, once per quantity) is stated in the README, which also shows the `Cents + int` compile error. Five budget entries added to `editors/nvim/test/dogfood_budget.json`. Requests filed: 038 (third hand-written catalog: ~25 boilerplate lines, JC-012's trigger is met), 039 (`Date` has no weekday), 040 (no two-argument `min`/`max`).

**See it working.** `ouro run examples/payroll/main.ouro`; `cargo test` (examples and the nvim typing test include payroll), clippy and fmt are clean.

**Dogfood numbers.** cents 0/1, model 0/3, main 0/6, deductions 2/3, rules 5/6 (cascades / max diagnostics). The two non-zero ones are the known `case [` cascade (line cut after `case [`); budgets use the measured numbers, and can drop once task 038 lands.

**Judgment calls.** No holidays; all deductions computed on gross; the bracket top is a 1,000,000.00 sentinel rather than an optional; `Row` list plus a `Date.of` check turns bad dates into "skipped" instead of building `Employee` with an optional date.

**Independent check** (uncommitted, ran in the scratchpad; output diffed byte for byte against `ouro run`):

```python
import datetime as dt
from fractions import Fraction
import math
def rhu(fr): return math.floor(Fraction(fr)+Fraction(1,2))
Y,M=2026,3
days=[dt.date(Y,M,d) for d in range(1,32)]
wd=[d for d in days if d.weekday()<5]
roster=[("Ada",(2024,1,15),("S",7800000)),("Bo",(2025,6,2),("H",2250,45)),("Cy",(2026,3,12),("S",5400000)),
("Di",(2026,3,23),("H",1800,30)),("Eli",(2026,4,1),("S",6000000)),("Fay",(2026,3,31),("H",3000,40)),
("Gus",(2026,2,30),("S",4800000)),("Hal",(2023,9,4),("H",1500,20))]
def dollars(c): return f"${c//100:,}.{c%100:02}"
def line(l,c): return f"  {l:<12}{dollars(c):>12}"
def tax(g):
    t=0;lo=0
    for up,bp in [(150000,0),(400000,1200),(10**8,2200)]:
        if g>lo: t+=(min(g,up)-lo)*bp
        lo=up
    return rhu(Fraction(t,10000))
slips=[];skips=[];out=[]
for n,(y,m,d),p in roster:
    try: st=dt.date(y,m,d)
    except ValueError: skips.append(f"{n}: start date {y}-{m:02}-{d:02} does not exist"); continue
    if st>days[-1]: skips.append(f"{n}: starts {st}, after the pay period"); continue
    if p[0]=="S": full=rhu(Fraction(p[1],12)); kind="salaried"
    else:
        r,h=p[1],p[2]; wk=Fraction(r*min(h,40))+Fraction(3,2)*r*max(h-40,0)
        full=rhu(wk*52/12); kind=f"hourly, {h} h/week"
    g=full if st<=days[0] else rhu(Fraction(full*len([x for x in wd if x>=st]),len(wd)))
    ds=[("pension",rhu(Fraction(g*5,100))),("income_tax",tax(g)),("health",min(rhu(Fraction(g*3,100)),7500))]
    net=g-sum(a for _,a in ds)
    slips.append((g,ds,net))
    out.append("\n".join([f"{n} ({kind})",line("gross",g)]+[line(k,a) for k,a in ds]+[line("net",net)]))
print("rejected catalog: duplicate rule id pension")
print("Payroll for 2026-03, deductions: pension, income_tax, health\n")
print("\n\n".join(out)); print()
print(f"Totals ({len(slips)} employees)")
print(line("gross",sum(s[0] for s in slips)))
for i,k in enumerate(["pension","income_tax","health"]): print(line(k,sum(s[1][i][1] for s in slips)))
print(line("net",sum(s[2] for s in slips)))
print("\nSkipped:")
for s in skips: print("  "+s)
```
