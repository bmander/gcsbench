+++
title = "A four-bar linkage that all but folds flat"
task = "move"
tags = ["linkage", "distance", "angle", "near-singular"]
sends = ["t"]
size = 65
frames = 36
exact = "C the apex of the triangle on BD with sides 35 and 15.005"
holds = [
  "A = [0, 0]",
  "D = [40, 0]",
  "B = [10*cos(t), 10*sin(t)]",
  "dist(B, C) = 35",
  "dist(D, C) = 15.005",
]

[let]
t = "2*pi*s"

[answer]
A = [0, 0]
D = [40, 0]
B = ["10*cos(t)", "10*sin(t)"]
C = "apex(B, D, 35, 15.005)"

[draw]
lines = [["A", "D"], ["A", "B"], ["B", "C"], ["D", "C"]]
trace = ["C", "B"]
+++

Four rods pinned end to end. The ground runs from $A = (0, 0)$ to $D = (40, 0)$ and is held. The crank
$AB$ is 10 long, the coupler $BC$ 35 and the rocker $DC$ 15.005.

The crank stands at the angle $t$ from the ground, in radians, anticlockwise, and $t$ runs from 0
to $2\pi$. With the crank pointing away from $D$, $BD$ is 50 long and the other two rods reach only
50.005: the linkage is almost straight, with $C$ a third of a unit above the line. It never quite folds, so
$C$ stays above $BD$ all the way round, where it starts.

The mirror image, with $C$ below, is then only two thirds of a unit away.
