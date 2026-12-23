+++
title = "A bent pipe, turned until it touches another"
task = "solve"
tags = ["NURBS curve", "distance", "tangent", "revolute"]
size = 100
exact = "a = atan(3/4), touching halfway along both: P = (60, 20, 10), Q = (62, 10, 21)"
holds = [
  "nearest(held, P) = P",
  "nearest(arm, Q) = Q",
  "dist(P, Q) = 15",
  "dot(Q - P, tangent(held, P)) = 0",
  "dot(Q - P, tangent(arm, Q)) = 0",
]

[shapes.held]
degree = 2
poles = [[75, -10, -40], [65, 10, 20], [35, 70, 40]]
pipe = 7

[shapes.arm]
degree = 2
poles = [[0, 0, 29], "turn([67.2, -25.4, 23], [0, 0, 1], a)", "turn([88, -66, 9], [0, 0, 1], a)"]
pipe = 8

[start]
a = 0
P = [70, 0, -8]
Q = [60, -30, 21]

[answer]
a = "atan(3/4)"
P = [60, 20, 10]
Q = [62, 10, 21]

[draw]
lines = [["P", "Q"], [[0, 0, -40], [0, 0, 50]]]
+++

Two bent pipes, each a tube round a Bézier curve of the second degree.

- One is held. Its radius is 7, and the poles of its middle line are $(75, -10, -40)$, $(65, 10, 20)$ and $(35, 70, 40)$.
- The other turns about the z axis. Its radius is 8. Before it is turned, the poles of its middle line are $(0, 0, 29)$, $(67.2, -25.4, 23)$ and
  $(88, -66, 9)$. It is then turned through the angle $a$, right-handed about the z axis.

At the start $a = 0$ and the pipes are clear of one another. The second is turned anticlockwise, seen from above, until it touches the first from outside,
without going through it. Find $a$, and the two points where the middle lines are nearest: $P$ on the held pipe's and $Q$ on the turning one's.

The pipes touch there where the middle lines are 15 apart, and the line $PQ$ is square to them both.
