+++
title = "A ball rolled over freeform hills"
task = "move"
tags = ["NURBS surface", "tangent", "sphere"]
sends = ["bx", "by"]
size = 100
frames = 48
exact = "the ball's center is a radius out along the surface's normal at T"
holds = [
  "x(O) = bx",
  "y(O) = by",
  "nearest(hills, T) = T",
  "dist(O, T) = 12",
  "dist(O, nearest(hills, O)) = 12",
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
u = "0.5 + 0.3*cos(2*pi*s)"
v = "0.5 + 0.3*sin(2*pi*s)"
contact = "patch(hills, u, v)"
center = "contact + normal(hills, contact)*12"
bx = "x(center)"
by = "y(center)"

[answer]
T = "contact"
O = "center"

[draw]
balls = [["O", 12]]
trace = ["T", "O"]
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

A ball of radius 12 rests on the hills from above, touching them at the point $T$. Its center $O$ is taken once round: its place seen from above,
$(b_x, b_y)$, is given each frame, and its height is whatever keeps it on the surface.
