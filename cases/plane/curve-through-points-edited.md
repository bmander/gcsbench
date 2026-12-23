+++
title = "A curve through five points, one of them moved"
task = "edit"
tags = ["NURBS curve", "interpolation", "points on curve"]
sends = ["qx", "qy"]
size = 120
exact = "the poles follow the point by 7/4 of its move and by -1/2 on either side"
holds = [
  "P0 = [0, 0]",
  "P1 = [8, 16]",
  "curve(road, 1) = [26, 33]",
  "Q = [qx, qy]",
  "curve(road, 2) = Q",
  "curve(road, 3) = [94, 27]",
  "P5 = [112, 20]",
  "P6 = [120, 4]",
]

[shapes.road]
degree = 3
knots = [0, 0, 0, 0, 1, 2, 3, 4, 4, 4, 4]
poles = ["P0", "P1", "P2", "P3", "P4", "P5", "P6"]

[let]
qx = "60 + 6*s"
qy = "18 + 32*s"

[answer]
Q = ["qx", "qy"]
P0 = [0, 0]
P1 = [8, 16]
P2 = "[24, 48] - [qx - 60, qy - 18]/2"
P3 = "[60, 6] + [qx - 60, qy - 18]*7/4"
P4 = "[96, 36] - [qx - 60, qy - 18]/2"
P5 = [112, 20]
P6 = [120, 4]

[draw]
lines = [["P0", "P1"], ["P1", "P2"], ["P2", "P3"], ["P3", "P4"], ["P4", "P5"], ["P5", "P6"]]
circles = [[[26, 33], 1.5], ["Q", 1.5], [[94, 27], 1.5]]
+++

A cubic spline has the seven poles $P_0, P_1, \ldots, P_6$, all of weight 1, and the knots
$0, 0, 0, 0, 1, 2, 3, 4, 4, 4, 4$. It is drawn through five points, which it meets at the parameters 0, 1, 2, 3 and 4:

$(0, 0)$, $(26, 33)$, $Q$, $(94, 27)$ and $(120, 4)$.

Its end handles are held too: $P_1 = (8, 16)$ and $P_5 = (112, 20)$. The spline starts with $Q$ at $(60, 18)$. Then $Q$ is
moved, in one step, to the place it is sent, $(q_x, q_y) = (66, 50)$. Find
the poles, with $Q$ on the curve.
