+++
title = "Where a curve bends to a given radius"
task = "solve"
tags = ["NURBS curve", "tangent", "curvature"]
size = 80
exact = "P = (29.4, 25.2) and O = (33.3375, 11.7), at the middle of the curve's parameter"
holds = [
  "nearest(hill, P) = P",
  "dist(O, P) = 14.0625",
  "dot(tangent(hill, P), unit(O - P)) = 0",
  "curvature(hill, P) = -1/14.0625",
]

[shapes.hill]
degree = 3
poles = [[0, 0], [18, 17], [38, 43], [84, -36]]
weights = [1, 3, 3, 1]

[start]
P = [24, 21]
O = [27, 8]

[answer]
P = [29.4, 25.2]
O = [33.3375, 11.7]

[draw]
circles = [["O", 14.0625]]
lines = [["O", "P"]]
+++

A cubic NURBS curve is held. Its poles are $(0, 0)$, $(18, 17)$, $(38, 43)$ and $(84, -36)$, with the weights 1, 3, 3
and 1: one span, with no knots inside it.

A circle of radius 14.0625 is the curve's circle of curvature at the point $P$. It touches the curve there, on the
inside of the bend, and has the same curvature. Find $P$ and the circle's center $O$.

The curve bends tighter than this at its top, and is this tight at a place on either side. $P$ is the one before the
top, as the curve runs from its first pole.
