+++
title = "A line of sight over a freeform hill"
task = "solve"
tags = ["NURBS surface", "tangent line", "point on line"]
size = 100
exact = "T = (40, 40, 33.2) and X = (80, 56, 32.3)"
holds = [
  "A = [-10, 20, 34.325]",
  "nearest(hill, T) = T",
  "cross(X - [65, 86, 62.3], unit([90, 36, 12.3] - [65, 86, 62.3])) = [0, 0, 0]",
  "cross(T - A, unit(X - A)) = [0, 0, 0]",
  "dot(normal(hill, T), unit(X - A)) = 0",
]

[shapes.hill]
degrees = [2, 2]
poles = [
  [[0, 0, 10], [0, 40, 22], [0, 80, 6]],
  [[40, 0, 24], [40, 40, 58], [40, 80, 18]],
  [[80, 0, 4], [80, 40, 20], [80, 80, 12]],
]
weights = [[1, 1, 1], [1, 2, 1], [1, 1, 1]]

[start]
A = [-10, 20, 34.325]
T = [30, 50, 33]
X = [75, 66, 42.3]

[answer]
A = [-10, 20, 34.325]
T = [40, 40, 33.2]
X = [80, 56, 32.3]

[draw]
lines = [["A", "X"], [[65, 86, 62.3], [90, 36, 12.3]]]
+++

A hill is one patch of a NURBS surface, quadratic both ways, and is held. Its poles, with x across and y down, stand at the
heights

| | y = 0 | y = 40 | y = 80 |
|---|---|---|---|
| x = 0 | 10 | 22 | 6 |
| x = 40 | 24 | 58 | 18 |
| x = 80 | 4 | 20 | 12 |

The middle pole has the weight 2 and the others 1.

A straight line starts at $A = (-10, 20, 34.325)$, which is held, just grazes the hill at the point $T$, and meets at
$X$ the straight wire from $(65, 86, 62.3)$ to $(90, 36, 12.3)$. Find $T$ and $X$: the line lies in the plane that touches the hill at $T$.
