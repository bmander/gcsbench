+++
title = "A tangent closure whose curvature jumps at both ends"
task = "solve"
tags = ["NURBS curve", "tangent", "curvature", "G1"]
size = 80
exact = "handles 20 and 10 long; the closure's curvature is half the first circle's at J and a third of the second's at K"
holds = [
  "J = [0, 0]",
  "K = [40, 20]",
  "tangent(closure, J) = [1, 0]",
  "tangent(closure, K) = [0, 1]",
  "curvature(closure, J) = 1/60",
  "curvature(closure, K) = 2/15",
]

[shapes.closure]
degree = 3
poles = ["J", "A", "B", "K"]

[start]
J = [0, 0]
A = [14, 2]
B = [36, 8]
K = [40, 20]

[answer]
J = [0, 0]
A = [20, 0]
B = [40, 10]
K = [40, 20]

[draw]
circles = [[[0, 30], 30], [[35, 20], 5]]
lines = [["J", "A"], ["K", "B"]]
+++

Two circles are held: one of radius 30 about $(0, 30)$, and one of radius 5 about $(35, 20)$. A
curve runs anticlockwise round the first as far as $J = (0, 0)$, and anticlockwise round the
second from $K = (40, 20)$ on. Both points are held.

A cubic Bézier curve, with poles $J$, $A$, $B$ and $K$, closes the gap. At each end it has the
circle's direction there, tangent-continuous, but not the circle's curvature: at $J$ its
curvature is $1/60$, half the circle's $1/30$, and at $K$ it is $2/15$, a third of the circle's
$1/5$. The curvature jumps at both junctions, by a stated amount. Find the poles $A$ and $B$.

With both handles, $JA$ and $BK$, pointing along the closure, there is one such curve.
