+++
title = "An arm of two bars, dragged at almost full stretch"
task = "drag"
drag = "T"
tags = ["linkage", "distance", "near-singular"]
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
reach = "49.8 - 9.8*cos(2*pi*s)**2"
way = "-pi/6*cos(2*pi*s)"
px = "reach*cos(way)"
py = "reach*sin(way)"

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

Its tip $T$ is dragged by a pointer from 30° below the x axis to 30° above it and back again. The
pointer is 40 from $O$ at either end of its way, and 49.8 from it as it crosses the axis: the arm, 50 long, is
then almost straight, with its elbow $E$ only 2.2 from the way from $O$ to $T$.

The pointer is always within the arm's reach, so the tip should be where the pointer is, and the
elbow, which starts to the left of the way from $O$ to $T$, should stay on that side.
