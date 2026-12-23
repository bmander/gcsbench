+++
title = "A curve that joins two arcs with no jump in curvature"
task = "solve"
tags = ["NURBS curve", "tangent", "curvature", "G2"]
size = 80
exact = "handles 20 and 25 long"
holds = [
  "J = [0, 0]",
  "K = [65, 40]",
  "tangent(road, J) = [1, 0]",
  "tangent(road, K) = [0.6, 0.8]",
  "curvature(road, J) = 1/30",
  "curvature(road, K) = 1/78.125",
]

[shapes.road]
degree = 3
poles = ["J", "A", "B", "K"]

[start]
J = [0, 0]
A = [12, 3]
B = [42, 16]
K = [65, 40]

[answer]
J = [0, 0]
A = [20, 0]
B = [50, 20]
K = [65, 40]

[draw]
circles = [[[0, 30], 30], [[2.5, 86.875], 78.125]]
lines = [["J", "A"], ["K", "B"]]
+++

Two circles are held: one of radius 30 about $(0, 30)$, and one of radius 78.125 about $(2.5, 86.875)$. A road
runs anticlockwise round the first as far as $J = (0, 0)$, and anticlockwise round the second from $K = (65, 40)$ on.
Both points are held.

A cubic Bézier curve, with the poles $J$, $A$, $B$ and $K$, joins the two. At each end it has the direction of the
circle there, and the circle's curvature as well: 1/30 at $J$, where it sets out along the positive x axis, and 1/78.125 at $K$,
where it arrives along $(0.6, 0.8)$. Find the poles $A$ and $B$.

With both handles, $JA$ and $BK$, pointing along the road, there is one such curve.
