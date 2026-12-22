+++
title = "The common perpendicular of two skew lines"
task = "solve"
tags = ["line", "perpendicular", "incidence"]
size = 20
exact = "P = (3, 0, 0), Q = (3, 3, 4)"
holds = [
  "A = [-5, 0, 0]",
  "B = [10, 0, 0]",
  "C = [-1, -5, 10]",
  "D = [7, 11, -2]",
  "off(P, A, B) = 0",
  "off(Q, C, D) = 0",
  "dot(Q - P, unit(B - A)) = 0",
  "dot(Q - P, unit(D - C)) = 0",
]

[start]
A = [-5, 0, 0]
B = [10, 0, 0]
C = [-1, -5, 10]
D = [7, 11, -2]
P = [0, 1, 0]
Q = [5, 5, 3]

[answer]
A = [-5, 0, 0]
B = [10, 0, 0]
C = [-1, -5, 10]
D = [7, 11, -2]
P = [3, 0, 0]
Q = [3, 3, 4]

[draw]
lines = [["A", "B"], ["C", "D"], ["P", "Q"]]
+++

Two lines in space that do not meet: one through $A = (-5, 0, 0)$ and $B = (10, 0, 0)$, the other
through $C = (-1, -5, 10)$ and $D = (7, 11, -2)$. The four points are held.

$P$ is on the first line, $Q$ on the second, and the line $PQ$ is perpendicular to both. There is
one such pair of points.
