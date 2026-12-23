+++
title = "A shape turned and scaled to reach four walls"
task = "move"
tags = ["scalable set", "similar", "point on line"]
sends = ["d"]
size = 100
frames = 32
exact = "a similarity is linear in four numbers, and each wall is one equation"
holds = [
  "y(A) = 0",
  "x(B) = d",
  "y(C) = 90 - x(C)/5",
  "x(D) = 0",
  "C = A + (16*(B - A) + 13*turn90(B - A))/17",
  "D = A + (13*turn90(B - A) - (B - A))/17",
  "E = A + (10*(B - A) + 6*turn90(B - A))/17",
]

[let]
d = "80 + 16*s"
a = "(2.8*d - 180)/4.4"
b = "(450 - 4.8*d)/4.4"

[answer]
A = ["a + 3*b", 0]
B = ["x(A) + 4*a - b", "4*b + a"]
C = ["x(A) + 3*a - 4*b", "3*b + 4*a"]
D = ["x(A) - a - 3*b", "3*a - b"]
E = ["x(A) + 2*a - 2*b", "2*b + 2*a"]

[draw]
lines = [["A", "B"], ["B", "C"], ["C", "D"], ["D", "A"], ["E", "A"], ["E", "B"], ["E", "C"], ["E", "D"], [[0, 0], [96, 0]], [[0, 0], [0, 90]], [[0, 90], [96, 70.8]], [["d", 0], ["d", 80]]]
+++

A shape is five points that were drawn as

$A = (0, 0)$, $B = (4, 1)$, $C = (3, 4)$, $D = (-1, 3)$ and $E = (2, 2)$.

It is one scalable set: it may be moved, turned and scaled, but it keeps its proportions and its angles, and it is never turned over.

It is put between four walls, and is as large and as turned as makes each of four of its points reach one:

- $A$ is on the floor, $y = 0$;
- $B$ is on the right wall, $x = d$;
- $C$ is on the ceiling, which slopes: $y = 90 - x/5$;
- $D$ is on the left wall, $x = 0$.

$E$ goes with the rest. The right wall starts at $d = 80$, with $A = (55, 0)$, $B = (80, 70)$, $C = (25, 85)$, $D = (0, 15)$ and
$E = (45, 50)$, and is driven out to $d = 96$. The shape turns through more than 60° as it goes.
