+++
title = "A curve made longer"
task = "edit"
tags = ["NURBS curve", "curve length", "symmetric"]
sends = ["length"]
size = 60
exact = "the poles A and B go down from 12 to 45 below the ends"
holds = [
  "J = [0, 0]",
  "K = [60, 0]",
  "x(A) = 10",
  "x(B) = 50",
  "y(A) = y(B)",
  "span(cable, J, K) = length",
]

[let]
depth = "12 + 33*s"
length = "span(slung, [0, 0], [60, 0])"

[shapes.cable]
degree = 3
poles = ["J", "A", "B", "K"]
weights = [1, 2, 2, 1]

[shapes.slung]
degree = 3
poles = [[0, 0], [10, "-depth"], [50, "-depth"], [60, 0]]
weights = [1, 2, 2, 1]
hidden = true

[answer]
J = [0, 0]
K = [60, 0]
A = [10, "-depth"]
B = [50, "-depth"]

[draw]
lines = [["J", "A"], ["K", "B"]]
+++

A cubic NURBS curve hangs between $J = (0, 0)$ and $K = (60, 0)$, which are held. Its poles are $J$, $A$, $B$
and $K$, with the weights 1, 2, 2 and 1. $A$ stays on the line $x = 10$ and $B$ on the line $x = 50$, at the same height.

The length of the curve from $J$ to $K$ is given. It starts at about 65.5, with $A$ and $B$ 12 below the
ends, and is then changed to about 105.7 in one step. The curve goes on hanging down.
