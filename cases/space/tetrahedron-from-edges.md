+++
title = "A tetrahedron from its six edges"
task = "solve"
tags = ["distance"]
size = 10
exact = "P = (2, 3, 6)"
holds = [
  "A = [0, 0, 0]",
  "[y(B), z(B)] = [0, 0]",
  "z(C) = 0",
  "dist(A, B) = 8",
  "dist(A, C) = 6",
  "dist(B, C) = 10",
  "dist(A, P) = 7",
  "dist(B, P) = 9",
  "dist(C, P) = 7",
]

[start]
A = [0, 0, 0]
B = [7, 0, 0]
C = [1, 5, 0]
P = [3, 2, 4]

[answer]
A = [0, 0, 0]
B = [8, 0, 0]
C = [0, 6, 0]
P = [2, 3, 6]

[draw]
lines = [["A", "B"], ["B", "C"], ["C", "A"], ["A", "P"], ["B", "P"], ["C", "P"]]
+++

A tetrahedron $ABCP$ whose edges are $AB = 8$, $AC = 6$, $BC = 10$, $AP = 7$, $BP = 9$ and $CP = 7$. The
corner $A$ is held at the origin, $B$ lies on the x axis and $C$ in the plane $z = 0$.

The start is a rough sketch of it, with $B$ at positive $x$, $C$ at positive $y$ and $P$ above the
base, and so is the answer. Its mirror images have the same edges and are not.
