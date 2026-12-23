+++
title = "A road that joins a line and an arc, smooth to the third order"
task = "solve"
tags = ["Bézier curve", "tangent", "curvature", "G3"]
size = 120
exact = "worked back from the end: each condition gives one pole"
holds = [
  "J = [0, 0]",
  "K = [115, 45]",
  "dist(J, A) = 20",
  "dist(D, K) = 20",
  "tangent(road, J) = [1, 0]",
  "tangent(road, K) = [0.6, 0.8]",
  "curvature(road, J) = 0",
  "curvature(road, K) = 1/100",
  "quickening(road, J) = 0",
  "quickening(road, K) = 0",
]

[shapes.road]
degree = 5
poles = ["J", "A", "B", "C", "D", "K"]

[start]
J = [0, 0]
A = [20, 0]
B = [45, 3]
C = [68, 6]
D = [100, 24]
K = [115, 45]

[answer]
J = [0, 0]
A = [20, 0]
B = [37.5, 0]
C = [75, 0]
D = [103, 29]
K = [115, 45]

[draw]
circles = [[[35, 105], 100]]
lines = [[[-40, 0], "J"], ["J", "A"], ["K", "D"]]
+++

A straight road comes in along the x axis from the left, as far as $J = (0, 0)$. A round one, of radius 100 about $(35, 105)$,
sets out anticlockwise from $K = (115, 45)$, in the direction $(0.6, 0.8)$. Both points are held.

A Bézier curve of the fifth degree joins them, with the poles $J$, $A$, $B$, $C$, $D$ and $K$. Its end handles $JA$ and $DK$
are both 20 long. At each end it agrees with the road it meets to the third order:

- in direction;
- in curvature: 0 at $J$ and 1/100 at $K$, turning left;
- and in how fast its curvature changes along it: at both ends, not at all.

A car driven along it feels the turn come on with neither a step nor a corner in the sideways push. Find the poles $A$,
$B$, $C$ and $D$.
