"""Estimating pi by throwing random darts.

The same program as main.ouro, written the usual Python way:

    time python3 examples/pi/main.py
"""

from dataclasses import dataclass

EXPERIMENTS = 10000
DARTS = 1000

# Histogram bins, counted in hits: 5 hits out of 1,000 darts is 0.02 of pi.
LOWEST = 735
BIN = 5
BINS = 19


@dataclass(frozen=True)
class Point:
    x: float
    y: float

    @property
    def inside_circle(self) -> bool:
        return self.x * self.x + self.y * self.y < 1.0


@dataclass(frozen=True)
class Experiment:
    darts: int
    hits: int

    @property
    def estimate(self) -> float:
        return 4.0 * self.hits / self.darts


def next_seed(seed: int) -> int:
    """A small random number generator (a linear congruential generator), so
    Ouro and Python draw exactly the same numbers."""
    return (1103515245 * seed + 12345) % 2147483648


def to_unit(seed: int) -> float:
    return seed / 2147483648.0


def run_experiment(number: int) -> Experiment:
    seed = number
    hits = 0
    for _ in range(DARTS):
        x_seed = next_seed(seed)
        seed = next_seed(x_seed)
        dart = Point(x=to_unit(x_seed), y=to_unit(seed))
        if dart.inside_circle:
            hits += 1
    return Experiment(darts=DARTS, hits=hits)


def bin_of(e: Experiment) -> int:
    b = (e.hits - LOWEST) // BIN
    return max(0, min(b, BINS - 1))


def main() -> None:
    experiments = [run_experiment(n) for n in range(EXPERIMENTS)]

    darts = sum(e.darts for e in experiments)
    hits = sum(e.hits for e in experiments)
    overall = Experiment(darts=darts, hits=hits)
    print(f"pi is about {overall.estimate:.5f}, from {darts:,} darts")
    print()

    counts = [0] * BINS
    for e in experiments:
        counts[bin_of(e)] += 1
    most = max(counts)
    print(f"Estimates from {EXPERIMENTS:,} experiments of {DARTS:,} darts each:")
    for b, count in enumerate(counts):
        low = 4.0 * (LOWEST + b * BIN) / DARTS
        print(f"  {low:.2f}  {count:>5}  {'#' * (count * 50 // most)}")


if __name__ == "__main__":
    main()
