+++
title = "A mast that stands a long way from the origin"
task = "move"
tags = ["distance", "far from the origin", "chain"]
sends = ["w"]
size = 40
frames = 20
exact = "each joint the summit of the tetrahedron on the three before it"
holds = [
  "P0 = [552317, 4180264, 312]",
  "[y(P1), z(P1)] = [4180264, 312]",
  "z(P2) = 312",
  "dist(P0, P1) = 10",
  "dist(P0, P2) = 10",
  "dist(P1, P2) = 10",
  "dist(P{i}, P{i+3}) = w",
  "dist(P{i+1}, P{i+3}) = 10",
  "dist(P{i+2}, P{i+3}) = 10",
]

[repeat]
i = 8

[let]
w = "10 + 4*s"

[answer]
P0 = [552317, 4180264, 312]
P1 = [552327, 4180264, 312]
P2 = [552322, "4180264 + 5*sqrt(3)", 312]
"P{i+3}" = "summit(P{i}, P{i+1}, P{i+2}, w, 10, 10)"

[draw]
lines = [["P0", "P1"], ["P0", "P2"], ["P1", "P2"], ["P{i}", "P{i+3}"], ["P{i+1}", "P{i+3}"], ["P{i+2}", "P{i+3}"]]
trace = ["P10"]
about = [552317, 4180264, 312]
+++

A mast of eight tetrahedra, stacked face to face, is drawn in meters on a national survey grid, four thousand kilometers from the
grid's origin. It has 11 joints and 27 rods. $P_0$ is held at $(552317, 4180264, 312)$. $P_1$ is held to the line through $P_0$ along the x axis, on the
side of greater x, and $P_2$ to the level plane through $P_0$, on the side of greater y.

Every joint is tied by rods to the three before it. Those to the next joint and to the next but one,
$P_iP_{i+1}$ and $P_iP_{i+2}$, are 10 long. Those to the third, $P_iP_{i+3}$, all have the length $w$, which runs
from 10 to 14.

No tetrahedron turns inside out: $P_{i+3}$ stays on the side of the triangle $P_iP_{i+1}P_{i+2}$ from which its corners run
anticlockwise. Where the mast stands should make no difference: a solver is graded to the same part of the mast's own 40
as anywhere.
