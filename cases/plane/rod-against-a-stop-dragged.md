+++
title = "A rod dragged against its stop"
task = "drag"
drag = "P"
tags = ["distance", "limit"]
sends = ["px", "py"]
size = 60
frames = 48
exact = "P goes no farther than 48, where Q is down to 14"
holds = [
  "y(P) = 0",
  "x(Q) = 0",
  "dist(P, Q) = 50",
  "y(Q) >= 14",
]

[let]
px = "20 + 42*sin(pi*s)"
py = "0"

[answer]
P = ["min(px, 48)", 0]
Q = [0, "sqrt(2500 - min(px, 48)**2)"]

[draw]
lines = [["P", "Q"], [[0, 0], [62, 0]], [[0, 14], [0, 50]]]
trace = ["P"]
+++

A rod $PQ$, 50 long, has its end $P$ on the x axis and its end $Q$ on the y axis, above the origin. A stop keeps $Q$ from
going lower than 14: its height is 14 or more.

$P$ starts at $(20, 0)$ and is dragged by a pointer along the x axis, out to $(62, 0)$ and back. Each frame gives the
pointer's place, $(p_x, p_y)$. Past 48 the stop holds the rod, and $P$ waits there, as near the pointer as it
can be, until the pointer comes back for it.
