# pingpong

Ranks four office ping-pong players from 13 match results. Each player has a
skill; the chance that `a` beats `b` is a logistic function of the skill
difference, and a Metropolis sampler draws skills from their posterior (a
standard normal prior times the likelihood of the results). It prints each
player's posterior mean skill and the acceptance rate.

The accept/reject step compares `log(u)` against the change in log posterior,
and the likelihood uses `log` and `exp`, so this is the example for the
`math` module.

## Run it

```
ouro run examples/pingpong/main.ouro
```

## What it uses

- `from math import exp, log`, as in Python.
- A hand-written linear congruential generator, so the output is the same on
  every run.
- A tail-recursive loop carrying the chain state (`sample`).
- A record of four skills with `replace`, and `match` on an `int` to pick a
  field (there is no safe indexing into a list that returns a plain `float`).
- `tuple[Skills, int]` as a return type, unpacked with `match`.
- f-string format specs (`:<5`, `:>7.2f`, `:.0f`).

## What was awkward

- Skills live in a record with `a`..`d` fields rather than a list, because
  `xs[i]` is `float | None` and there are no loops to update one element.
- Ouro has no random number generator yet, hence the LCG.
