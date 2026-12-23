+++
title = "A mast of twenty tetrahedra, drawn out"
task = "move"
tags = ["distance", "chain", "large"]
sends = ["w"]
size = 80
frames = 20
exact = "each joint the summit of the tetrahedron on the three before it"
holds = [
  "P0 = [0, 0, 0]",
  "[y(P1), z(P1)] = [0, 0]",
  "z(P2) = 0",
  "dist(P0, P1) = 10",
  "dist(P0, P2) = 10",
  "dist(P1, P2) = 10",
  "dist(P{i}, P{i+3}) = w",
  "dist(P{i+1}, P{i+3}) = 10",
  "dist(P{i+2}, P{i+3}) = 10",
]

[repeat]
i = 20

[let]
w = "10 + 4*s"

[answer]
P0 = [0, 0, 0]
P1 = [10, 0, 0]
P2 = [5, "5*sqrt(3)", 0]
"P{i+3}" = "summit(P{i}, P{i+1}, P{i+2}, w, 10, 10)"

[draw]
lines = [["P0", "P1"], ["P0", "P2"], ["P1", "P2"], ["P{i}", "P{i+3}"], ["P{i+1}", "P{i+3}"], ["P{i+2}", "P{i+3}"]]
trace = ["P22"]
+++

Twenty regular tetrahedra stacked face to face in a twisting mast: 23 joints and 63 rods. $P_0$ is held at the
origin, $P_1$ is on the x axis, to the right, and $P_2$ in the plane $z = 0$, on the side of positive y.

Every joint is tied by rods to the three before it. Those to the next joint and to the next but one,
$P_iP_{i+1}$ and $P_iP_{i+2}$, are 10 long. Those to the third, $P_iP_{i+3}$, all have the length $w$, which runs
from 10 to 14.

As $w$ grows the mast untwists and stretches, and its top swings about. No tetrahedron turns inside out: $P_{i+3}$
stays on the side of the triangle $P_iP_{i+1}P_{i+2}$ from which its corners run anticlockwise.
