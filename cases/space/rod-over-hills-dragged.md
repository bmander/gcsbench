+++
title = "A rod's foot dragged over freeform hills"
task = "drag"
drag = "P"
tags = ["NURBS surface", "point on surface", "distance"]
sends = ["px", "py", "pz"]
size = 100
frames = 48
exact = "Q is √(4900 − d²) above P, d being how far P is from the post"
holds = [
  "nearest(hills, P) = P",
  "x(Q) = 50",
  "y(Q) = 50",
  "dist(P, Q) = 70",
]

[shapes.hills]
degrees = [3, 3]
poles = [
  [[0, 0, 10], [0, 25, 14], [0, 50, 6], [0, 75, 18], [0, 100, 8]],
  [[25, 0, 20], [25, 25, 34], [25, 50, 16], [25, 75, 8], [25, 100, 12]],
  [[50, 0, 8], [50, 25, 18], [50, 50, 30], [50, 75, 14], [50, 100, 22]],
  [[75, 0, 16], [75, 25, 6], [75, 50, 12], [75, 75, 36], [75, 100, 18]],
  [[100, 0, 10], [100, 25, 20], [100, 50, 8], [100, 75, 16], [100, 100, 12]],
]
weights = [[1, 1, 1, 1, 1], [1, 2, 1, 1, 1], [1, 1, 1.5, 1, 1], [1, 1, 1, 2, 1], [1, 1, 1, 1, 1]]

[let]
u = "0.5 + 0.38*sin(2*pi*s)"
v = "0.5 + 0.38*sin(4*pi*s)"
contact = "patch(hills, u, v)"
px = "x(contact)"
py = "y(contact)"
pz = "z(contact)"

[answer]
P = "contact"
Q = "[50, 50, pz + sqrt(4900 - (px - 50)**2 - (py - 50)**2)]"

[draw]
lines = [["P", "Q"], [[50, 50, 60], [50, 50, 110]]]
trace = ["P"]
+++

A stretch of hills is a NURBS surface, cubic both ways, and is held. It has 25 poles, 25 apart in x and in y, at
the heights

| | y = 0 | y = 25 | y = 50 | y = 75 | y = 100 |
|---|---|---|---|---|---|
| x = 0 | 10 | 14 | 6 | 18 | 8 |
| x = 25 | 20 | 34 | 16 | 8 | 12 |
| x = 50 | 8 | 18 | 30 | 14 | 22 |
| x = 75 | 16 | 6 | 12 | 36 | 18 |
| x = 100 | 10 | 20 | 8 | 16 | 12 |

Three poles weigh more than 1: the one at $(25, 25)$ has the weight 2, the one at $(50, 50)$ 1.5, and the one at $(75, 75)$ 2.
The knots each way are 0, 1/2 and 1, the first and the last four times each.

A rod $PQ$, 70 long, stands with its foot $P$ on the hills. Its upper end $Q$ slides on an upright post, the line $x = 50$,
$y = 50$, and stays above $P$.

$P$ is dragged by a pointer in a figure of eight over the hills. Each frame gives the pointer's place, $(p_x, p_y, p_z)$, which is
always on the surface.
