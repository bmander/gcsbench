+++
title = "A four-bar linkage, its crank turned once round"
task = "move"
tags = ["linkage", "distance", "angle"]
sends = ["t"]
size = 65
frames = 36
exact = "C the apex of the triangle on BD with sides 35 and 25"
holds = [
  "A = [0, 0]",
  "D = [40, 0]",
  "B = [10*cos(t), 10*sin(t)]",
  "dist(B, C) = 35",
  "dist(D, C) = 25",
]

[let]
t = "2*pi*s"

[answer]
A = [0, 0]
D = [40, 0]
B = ["10*cos(t)", "10*sin(t)"]
C = "apex(B, D, 35, 25)"

[draw]
lines = [["A", "D"], ["A", "B"], ["B", "C"], ["D", "C"]]
trace = ["C", "B"]
+++

Four rods pinned end to end. The ground runs from $A = (0, 0)$ to $D = (40, 0)$ and is held. The crank
$AB$ is 10 long, the coupler $BC$ 35 and the rocker $DC$ 25.

The crank stands at the angle $t$ from the ground, in radians, anticlockwise, and $t$ runs from 0
to $2\pi$. The shortest rod and the longest are together shorter than the other two (Grashof's
condition), so the crank turns all the way round and the linkage never folds flat: $C$ stays above
the line $BD$, where it starts.
