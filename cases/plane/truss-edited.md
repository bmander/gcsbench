+++
title = "A strip of triangles, one side made longer"
task = "edit"
tags = ["distance", "chain"]
sends = ["w"]
size = 30
exact = "each joint the apex of the triangle before it"
holds = [
  "A = [0, 0]",
  "y(B) = 0",
  "dist(A, B) = w",
  "dist(A, C) = 10",
  "dist(B, C) = 10",
  "dist(C, D) = 10",
  "dist(B, D) = 10",
  "dist(D, E) = 10",
  "dist(B, E) = 10",
]

[let]
w = "10 + 7*s"

[answer]
A = [0, 0]
B = ["w", 0]
C = "apex(A, B, 10, 10)"
D = "apex(C, B, 10, 10)"
E = "apex(D, B, 10, 10)"

[draw]
lines = [["A", "B"], ["A", "C"], ["B", "C"], ["C", "D"], ["B", "D"], ["D", "E"], ["B", "E"]]
+++

Three equilateral triangles of side 10 stand side by side in a strip: $ABC$ on its base, $BCD$ on
its point, $BDE$ on its base. $A$ is held at the origin and $AB$ is horizontal, to the right.

The length $w$ of $AB$ is then changed from 10 to 17 and every other length stays 10. The first
triangle flattens and the two after it turn about $B$, each keeping the side it stood on: $C$ is above
$AB$, $D$ on the far side of $BC$ from $A$, and $E$ on the far side of $BD$ from $C$.

The edit is made in one step. Folding a triangle over its neighbor's side keeps every length too, and
is not the answer.
