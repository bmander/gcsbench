+++
title = "The rulings of a sheet bent between two curves"
task = "move"
tags = ["developable", "NURBS curve", "tangent plane"]
sends = ["d"]
size = 240
frames = 32
exact = "both curves lie on the tangents of the curve (60t, 60t^2, 40t^3)"
holds = [
  "nearest(low, P) = P",
  "nearest(high, Q) = Q",
  "x(P) = d",
  "dot(unit(Q - P), cross(tangent(low, P), tangent(high, Q))) = 0",
]

[let]
d = "36 + 48*s"
t = "(d - 30)/60"

[shapes.low]
degree = 3
poles = [[30, 0, 0], [50, 20, 0], [70, 60, 20], [90, 120, 100]]

[shapes.high]
degree = 3
weights = [1, 2, 4, 8]
poles = [[72, 0, 0], [92, 48, 0], [112, 116, 48], [132, 204, 184]]

[answer]
P = ["30 + 60*t", "60*t + 60*t*t", "60*t*t + 40*t*t*t"]
Q = ["72 + 60*t", "144*t + 60*t*t", "144*t*t + 40*t*t*t"]

[draw]
lines = [["P", "Q"]]
trace = ["P", "Q"]
+++

A flat sheet of metal is bent, without stretching, so that its two edges lie on two curves in space, both cubic Bézier curves:

- `low`, with poles $(30, 0, 0)$, $(50, 20, 0)$, $(70, 60, 20)$ and $(90, 120, 100)$ and equal weights;
- `high`, with poles $(72, 0, 0)$, $(92, 48, 0)$, $(112, 116, 48)$ and $(132, 204, 184)$ and weights 1, 2, 4 and 8.

A sheet that is only bent is made of straight lines, its rulings, and has one tangent plane all along each. So where the ruling
through $P$ on `low` meets `high`, at $Q$, the two curves' tangents and the line $PQ$ lie in one plane.

$P$ is driven along `low` by its x coordinate, $d$, from 36 to 84. At the start $P = (36, 6.6, 0.64)$ and
$Q = (78, 15, 1.48)$. Find the ruling's end $Q$ as $P$ goes. The curves' parameters do not pair the ends for you: at one
parameter, the two curves are at different rulings.
