from itertools import combinations
from math import sqrt

# the corners each middle is between: P12 first
EDGES = (
         (0, 2), (0, 4), (0, 6), (0, 8), (0, 9), (1, 3), (1, 4), (1, 6), (1, 10), (1, 11), (2, 5), (2, 7),
         (2, 8), (2, 9), (3, 5), (3, 7), (3, 10), (3, 11), (4, 6), (4, 8), (4, 10), (5, 7), (5, 8),
         (5, 10), (6, 9), (6, 11), (7, 9), (7, 11), (8, 10), (9, 11),
)


def mechanism(m, numbers):
    P = [m.point(f"P{i}") for i in range(42)]
    held = [p for p in range(42) if p in (12, 15, 24)]
    for p in held:
        m.joint("fixed", m.mark(None, m.at[f"P{p}"]), m.mark(P[p]))
    middle = {edge: 12 + i for i, edge in enumerate(EDGES)}
    for edge, p in middle.items():
        for corner in edge:
            m.distance(m.mark(P[corner]), m.mark(P[p]), 50 * sqrt(2 - sqrt(2 + 2 / sqrt(5))))
    # round each face, whose three edges are all there
    for a, b, c in combinations(range(12), 3):
        if {(a, b), (b, c), (a, c)} <= middle.keys():
            for p, q in combinations((middle[a, b], middle[b, c], middle[a, c]), 2):
                if not {p, q} <= set(held):
                    m.distance(m.mark(P[p]), m.mark(P[q]), 100 / (1 + sqrt(5)))
