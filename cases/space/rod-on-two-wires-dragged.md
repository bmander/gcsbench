+++
title = "A rod on two wires, dragged to the ends of its reach"
task = "drag"
drag = "P"
tags = ["distance", "point on line", "near-singular"]
sends = ["px", "py", "pz"]
size = 50
frames = 40
exact = "q = p/2 + √(481 − 3p²/4)"
holds = [
  "A = [0, 0, 0]",
  "B = [40, 0, 0]",
  "C = [0, 0, 12]",
  "D = [20, 20*sqrt(3), 12]",
  "cross(P - A, unit(B - A)) = [0, 0, 0]",
  "cross(Q - C, unit(D - C)) = [0, 0, 0]",
  "dist(P, Q) = 25",
]

[let]
px = "25.3*sin(2*pi*s)"
py = "0"
pz = "0"
q = "px/2 + sqrt(481 - 0.75*px**2)"

[answer]
A = [0, 0, 0]
B = [40, 0, 0]
C = [0, 0, 12]
D = [20, "20*sqrt(3)", 12]
P = ["px", 0, 0]
Q = ["q/2", "q*sqrt(3)/2", 12]

[draw]
lines = [["A", "B"], ["C", "D"], ["P", "Q"]]
trace = ["P", "Q"]
+++

Two straight wires pass 12 apart and never meet. One is the line through $A = (0, 0, 0)$ and $B = (40, 0, 0)$, the
other the line through $C = (0, 0, 12)$ and $D = (20, 20\sqrt3, 12)$, at 60° to it. All four points are held, and the
wires run on beyond them.

A rod $PQ$, 25 long, has its end $P$ on the first wire and its end $Q$ on the second. $P$ is dragged by a pointer
from $A$ to $(25.3, 0, 0)$, back to $(-25.3, 0, 0)$, and home. Each frame gives the pointer's place, $(p_x, p_y, p_z)$.

The rod can reach 25.324 either way, and no farther. There it stands square to the second wire, and the two places
$Q$ could be, one to either side, run together. The pointer stops a little short of that at both ends, where
the two are 2 apart, and $Q$ should go back the way it came: it stays on the side it started on, toward $D$.
