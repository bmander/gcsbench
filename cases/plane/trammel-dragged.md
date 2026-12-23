+++
title = "The trammel of Archimedes, dragged by its pen"
task = "drag"
drag = "T"
tags = ["linkage", "distance", "point on line"]
sends = ["px", "py"]
size = 70
frames = 40
exact = "T on the ellipse x²/35² + y²/15² = 1"
holds = [
  "O = [0, 0]",
  "y(U) = 0",
  "x(V) = 0",
  "dist(U, V) = 20",
  "off(T, U, V) = 0",
  "dist(U, T) = 15",
]

[let]
a = "pi/5 + 2*pi*s"
px = "35*cos(a)"
py = "15*sin(a)"

[answer]
O = [0, 0]
U = ["20*cos(a)", 0]
V = [0, "-20*sin(a)"]
T = ["px", "py"]

[draw]
lines = [["O", "U"], ["O", "V"], ["V", "T"]]
trace = ["T"]
+++

A straight bar carries two sliders, $U$ and $V$, 20 apart. $U$ slides on the x axis and $V$ on the y axis,
which cross at $O = (0, 0)$, held. The pen $T$ is on the line of $V$ and $U$, 15 beyond $U$.

The pen is dragged by a pointer once round, anticlockwise from $(35\cos 36°, 15\sin 36°)$. The pointer
stays on the ellipse the pen can draw, so the pen should be where it is. Each slider passes through the
crossing twice and goes on to the other side of it, and the pen stays beyond $U$.
