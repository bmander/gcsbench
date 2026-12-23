+++
title = "One plane resting on three freeform bumps"
task = "solve"
tags = ["NURBS surface", "tangent plane"]
size = 100
exact = "the plane z = 30 + x/10 − y/20, which touches each bump at its middle"
holds = [
  "nearest(one, P) = P",
  "nearest(two, Q) = Q",
  "nearest(three, R) = R",
  "cross(normal(one, P), normal(two, Q)) = [0, 0, 0]",
  "cross(normal(one, P), normal(three, R)) = [0, 0, 0]",
  "dot(normal(one, P), unit(Q - P)) = 0",
  "dot(normal(one, P), unit(R - P)) = 0",
]

[shapes.one]
degrees = [2, 2]
poles = [
  [[0, 0, 14], [0, 20, 12], [0, 40, 19]],
  [[20, 0, 20], [20, 20, 52], [20, 40, 17]],
  [[40, 0, 22], [40, 20, 18], [40, 40, 15]],
]
weights = [[1, 1, 1], [1, 2, 1], [1, 1, 1]]

[shapes.two]
degrees = [2, 2]
poles = [
  [[70, 10, 18], [70, 30, 21], [70, 50, 24]],
  [[90, 10, 27], [90, 30, 58], [90, 50, 24]],
  [[110, 10, 27], [110, 30, 27], [110, 50, 19]],
]
weights = [[1, 1, 1], [1, 2, 1], [1, 1, 1]]

[shapes.three]
degrees = [2, 2]
poles = [
  [[30, 70, 15], [30, 90, 10], [30, 110, 17]],
  [[50, 70, 20], [50, 90, 51], [50, 110, 21]],
  [[70, 70, 21], [70, 90, 19], [70, 110, 9]],
]
weights = [[1, 1, 1], [1, 2, 1], [1, 1, 1]]

[start]
P = [25, 15, 30]
Q = [85, 34, 36]
R = [56, 86, 29]

[answer]
P = [20, 20, 31]
Q = [90, 30, 37.5]
R = [50, 90, 30.5]

[draw]
lines = [["P", "Q"], ["Q", "R"], ["R", "P"]]
+++

Three bumps are held, each one patch of a NURBS surface, quadratic both ways. Each has nine poles, on a square grid 20
apart, and the middle one has the weight 2 and the others 1. The heights of the poles, a row for each x and in the
order of y:

- the first, with x = 0, 20, 40 and y = 0, 20, 40: 14, 12, 19; 20, 52, 17; 22, 18, 15;
- the second, with x = 70, 90, 110 and y = 10, 30, 50: 18, 21, 24; 27, 58, 24; 27, 27, 19;
- the third, with x = 30, 50, 70 and y = 70, 90, 110: 15, 10, 17; 20, 51, 21; 21, 19, 9.

A flat plate rests on all three, from above. Find where it touches the first ($P$), the second ($Q$) and the
third ($R$). One plane touches the three surfaces there.
