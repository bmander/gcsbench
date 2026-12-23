+++
title = "A triangle whose sides are given by equations"
task = "solve"
tags = ["equation", "distance", "perimeter"]
size = 30
exact = "the triangle of sides 26, 28 and 30"
holds = [
  "A = [0, 0]",
  "y(B) = 0",
  "dist(A, B) + dist(B, C) + dist(C, A) = 84",
  "dist(B, C) = 2*dist(C, A) - 22",
  "y(C) = dist(A, B) - 4",
]

[start]
A = [0, 0]
B = [24, 0]
C = [13, 20]

[answer]
A = [0, 0]
B = [28, 0]
C = [10, 24]

[draw]
lines = [["A", "B"], ["B", "C"], ["C", "A"]]
+++

A triangle $ABC$ has $A$ held at the origin, $B$ on the x axis to the right of it, and $C$ above. None of its
dimensions is a number. Three equations tie them together:

- the perimeter, $AB + BC + CA$, is 84;
- $BC = 2\,CA - 22$;
- the height of $C$ above $AB$ is $AB - 4$.

Two triangles answer to that. Find the one whose angles are all acute.
