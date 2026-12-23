+++
title = "A plane through two points, touching a saddle"
task = "solve"
tags = ["NURBS surface", "tangent plane", "normal"]
size = 100
exact = "T = (40, 40, 19.2), where the surface rises 3 in 40 along x and falls 1 in 40 along y"
holds = [
  "nearest(saddle, T) = T",
  "dot(normal(saddle, T), unit([95, 20, 23.825] - T)) = 0",
  "dot(normal(saddle, T), unit([10, 100, 15.45] - T)) = 0",
  "dist(N, T) = 30",
  "cross(normal(saddle, T), unit(N - T)) = [0, 0, 0]",
]

[shapes.saddle]
degrees = [2, 2]
poles = [
  [[0, 0, 16], [0, 40, 34], [0, 80, 12]],
  [[40, 0, 4], [40, 40, 20], [40, 80, 0]],
  [[80, 0, 20], [80, 40, 38], [80, 80, 24]],
]
weights = [[1, 1, 1], [1, 2, 1], [1, 1, 1]]

[start]
T = [50, 30, 20]
N = [50, 30, 50]

[answer]
T = [40, 40, 19.2]
N = "T + unit([-0.075, 0.025, 1])*30"

[draw]
lines = [["T", "N"], ["T", [95, 20, 23.825]], ["T", [10, 100, 15.45]], [[95, 20, 23.825], [10, 100, 15.45]]]
+++

A saddle is one patch of a NURBS surface, quadratic both ways, and is held. Its poles stand at the heights

| | y = 0 | y = 40 | y = 80 |
|---|---|---|---|
| x = 0 | 16 | 34 | 12 |
| x = 40 | 4 | 20 | 0 |
| x = 80 | 20 | 38 | 24 |

The middle pole has the weight 2 and the others 1.

A plane passes through the two points $(95, 20, 23.825)$ and $(10, 100, 15.45)$, which are held, and touches the saddle at
the point $T$. A pole $TN$, 30 long, stands square to the plane at $T$, pointing up. Find $T$ and $N$. The one wanted is near
the middle of the patch.
