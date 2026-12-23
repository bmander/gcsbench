+++
title = "The line that crosses four lines"
task = "solve"
tags = ["point on line", "collinear"]
size = 30
exact = "along (2, 1, 2), through (2, 1, 5)"
holds = [
  "A = [-16, -3, -3]",
  "B = [4, -3, -3]",
  "C = [-2, -11, 1]",
  "D = [-2, 9, 1]",
  "E = [2, 1, -5]",
  "F = [2, 1, 15]",
  "G = [2, 16, 5]",
  "H = [14, -8, 17]",
  "cross(P - A, unit(B - A)) = [0, 0, 0]",
  "cross(Q - C, unit(D - C)) = [0, 0, 0]",
  "cross(R - E, unit(F - E)) = [0, 0, 0]",
  "cross(S - G, unit(H - G)) = [0, 0, 0]",
  "cross(R - P, unit(Q - P)) = [0, 0, 0]",
  "cross(S - P, unit(Q - P)) = [0, 0, 0]",
]

[start]
A = [-16, -3, -3]
B = [4, -3, -3]
C = [-2, -11, 1]
D = [-2, 9, 1]
E = [2, 1, -5]
F = [2, 1, 15]
G = [2, 16, 5]
H = [14, -8, 17]
P = [-9, -3, -3]
Q = [-2, 2, 1]
R = [2, 1, 7]
S = [10, 0, 13]

[answer]
P = [-6, -3, -3]
Q = [-2, -1, 1]
R = [2, 1, 5]
S = [8, 4, 11]

[draw]
lines = [["A", "B"], ["C", "D"], ["E", "F"], ["G", "H"], ["P", "S"]]
+++

Four lines in space, no two of which meet, are held by two points on each: $AB$ through $(-16, -3, -3)$ and
$(4, -3, -3)$, $CD$ through $(-2, -11, 1)$ and $(-2, 9, 1)$, $EF$ through $(2, 1, -5)$ and $(2, 1, 15)$, and $GH$
through $(2, 16, 5)$ and $(14, -8, 17)$.

A fifth line crosses all four, at $P$ on $AB$, $Q$ on $CD$, $R$ on $EF$ and $S$ on $GH$. So each of the four
points is on its own line, and all four are in one line. Lines may be crossed beyond the points that hold
them.

Four lines in general have two such crossings. The one asked for is the one near the start, which has
$P$, $Q$, $R$ and $S$ in that order.
