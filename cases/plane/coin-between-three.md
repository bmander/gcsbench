+++
title = "The coin between three coins"
task = "solve"
tags = ["circle", "tangent"]
size = 100
exact = "r = 6, at (21, 20)"
holds = [
  "A = [0, 0]",
  "B = [69, 0]",
  "C = [0, 92]",
  "dist(A, P) = 23 + r",
  "dist(B, P) = 46 + r",
  "dist(C, P) = 69 + r",
]

[start]
A = [0, 0]
B = [69, 0]
C = [0, 92]
P = [45, 45]
r = 25

[answer]
P = [21, 20]
r = 6

[draw]
circles = [["A", 23], ["B", 46], ["C", 69], ["P", "r"]]
+++

Three coins lie on a table, each touching the other two. They are held: one of radius 23 about
$A = (0, 0)$, one of 46 about $B = (69, 0)$ and one of 69 about $C = (0, 92)$.

A fourth circle lies in the gap between them and touches all three from outside. Find its center $P$ and its
radius $r$. The start is a circle far too large, which overlaps two of the coins.

Descartes' theorem gives its curvature: $\frac1{23} + \frac1{46} + \frac1{69} + 2\sqrt{\frac{1}{23\cdot46} +
\frac{1}{46\cdot69} + \frac{1}{69\cdot23}} = \frac16$.
