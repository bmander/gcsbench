+++
title = "A tripod that almost goes flat"
task = "move"
tags = ["distance", "near-singular"]
sends = ["l1", "l2", "l3"]
size = 20
frames = 36
exact = "P the summit of the tetrahedron on the feet"
holds = [
  "A = [10, 0, 0]",
  "B = [-5, 5*sqrt(3), 0]",
  "C = [-5, -5*sqrt(3), 0]",
  "dist(A, P) = l1",
  "dist(B, P) = l2",
  "dist(C, P) = l3",
]

[let]
path = ["6*cos(2*pi*s)", "3*sin(4*pi*s)", "4.1 + 3.9*cos(4*pi*s)"]
l1 = "dist(path, [10, 0, 0])"
l2 = "dist(path, [-5, 5*sqrt(3), 0])"
l3 = "dist(path, [-5, -5*sqrt(3), 0])"

[answer]
A = [10, 0, 0]
B = [-5, "5*sqrt(3)", 0]
C = [-5, "-5*sqrt(3)", 0]
P = "summit(A, B, C, l1, l2, l3)"

[draw]
lines = [["A", "P"], ["B", "P"], ["C", "P"], ["A", "B"], ["B", "C"], ["C", "A"]]
trace = ["P"]
+++

Three legs stand on the floor $z = 0$ at $A = (10, 0, 0)$, $B = (-5, 5\sqrt3, 0)$ and $C = (-5, -5\sqrt3, 0)$,
which are held, and meet at $P$. The lengths of the legs are driven: $AP = l_1$, $BP = l_2$ and
$CP = l_3$.

$P$ starts 8 above the floor. Twice on its way it sweeps across the middle only 0.2 above it, the legs almost
flat. It never touches the floor, so it stays above. The mirror image below keeps every length, and at
those two places it is 0.4 away.
