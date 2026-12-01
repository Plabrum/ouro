# pi

Estimates pi by throwing random darts, the classic Monte Carlo experiment.

Throw darts at random into a 1 x 1 square. A quarter circle of radius 1
covers pi/4 of the square, so 4 x (the fraction of darts that land inside
it) estimates pi. One experiment throws 1,000 darts. The program runs 10,000
experiments, 10 million darts in all, and prints the overall estimate and a
histogram of the single-experiment estimates:

```
pi is about 3.14160, from 10,000,000 darts

Estimates from 10,000 experiments of 1,000 darts each:
  ...
  3.08    882  #############################
  3.10   1231  #########################################
  3.12   1468  #################################################
  3.14   1479  ##################################################
  3.16   1369  ##############################################
  3.18   1052  ###################################
  ...
```

Random darts pile up into a bell curve around pi. Its width shows how far off
a single 1,000-dart experiment can be.

## Run it

```
ouro run examples/pi/main.ouro
```

## Compare with Python

`main.py` is the same program written the usual Python way and prints exactly
the same output. Both use the same small random number generator, so they
throw the same darts. To compare speed, build a binary first so compile time
isn't counted:

```
ouro build examples/pi/main.ouro -o pi && time ./pi
time python3 examples/pi/main.py
```

The Ouro binary takes about 0.13 s and Python about 7 s, roughly 55 times
faster.

Side by side:

| | Ouro | Python |
|---|---|---|
| A data type | `record Point:` | `@dataclass(frozen=True) class Point:` |
| A computed value | `property inside_circle(self) -> bool:` | `@property def inside_circle(self) -> bool:` |
| Throwing 1,000 darts | a function that calls itself with `left - 1` (compiled to a loop) | a `for` loop with `hits += 1` |
| Counting per bin | a comprehension per bin | `counts[bin_of(e)] += 1` |
| `max(counts)` | `int \| None` (the list might be empty), so `except: return` | an `int`, or `ValueError` if empty |
