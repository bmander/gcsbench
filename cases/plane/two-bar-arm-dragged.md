+++
title = "An arm of two bars, dragged by its tip"
task = "drag"
drag = "T"
tags = ["linkage", "distance"]
sends = ["px", "py"]
size = 50
frames = 40
exact = "E the apex of the triangle on OT with sides 30 and 20"
holds = [
  "O = [0, 0]",
  "dist(O, E) = 30",
  "dist(E, T) = 20",
]

[let]
px = "28 + 16*cos(2*pi*s)"
py = "8 + 16*sin(2*pi*s)"

[answer]
O = [0, 0]
T = ["px", "py"]
E = "apex(O, T, 30, 20)"

[draw]
lines = [["O", "E"], ["E", "T"]]
trace = ["T", "E"]
+++

An arm of two bars: $OE$, 30 long, turns about $O = (0, 0)$, and $ET$, 20 long, turns about its end
$E$. The arm has two freedoms, and nothing else holds it.

Its tip $T$ is dragged by a pointer once round the circle of radius 16 about $(28, 8)$, anticlockwise
from $(44, 8)$. The pointer is always within the arm's reach, so the tip should be where the pointer
is, and the elbow $E$, which starts to the left of the way from $O$ to $T$, should stay on that side.
