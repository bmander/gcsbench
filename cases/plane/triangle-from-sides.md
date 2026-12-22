+++
title = "A triangle from its three sides"
task = "solve"
tags = ["distance"]
size = 15
exact = "C = (5, 12)"
holds = [
  "A = [0, 0]",
  "y(B) = 0",
  "dist(A, B) = 14",
  "dist(A, C) = 13",
  "dist(B, C) = 15",
]

[start]
A = [0, 0]
B = [10, 1]
C = [6, 8]

[answer]
A = [0, 0]
B = [14, 0]
C = [5, 12]

[draw]
lines = [["A", "B"], ["B", "C"], ["C", "A"]]
+++

A triangle $ABC$ whose sides are $AB = 14$, $AC = 13$ and $BC = 15$. The corner $A$ is held at the
origin and the side $AB$ is horizontal.

The start is a rough sketch of it, $B$ to the right of $A$ and $C$ above them, and so is the
answer: the triangle below the axis and those to the left have the same sides, and are other
triangles.
