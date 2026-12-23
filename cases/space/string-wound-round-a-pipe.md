+++
title = "A tight string, wound more than twice round a pipe"
task = "move"
tags = ["tangent", "cylinder", "helix", "shortest", "turns"]
sends = ["bx", "by", "bz"]
size = 60
frames = 72
exact = "unrolled, the string is one straight line"
tex = "z = 30\\,\\frac{\\ell}{24 + 10\\beta + 24}"
holds = [
  "hypot(x(P), y(P)) = 10",
  "hypot(x(Q), y(Q)) = 10",
  "dot([x(P), y(P)], [x(P) + 24, y(P) + 10])/10 = 0",
  "dot([x(Q), y(Q)], [x(Q) - bx, y(Q) - by])/10 = 0",
  "z(P) = bz - z(Q)",
  "phase(2.4*(z(Q) - z(P))/z(P) - atan2(y(Q), x(Q)) + atan2(y(P), x(P))) = 0",
]

[let]
beta = "pi/2 + 4*pi*s"
bx = "10*cos(beta - pi/2) - 24*sin(beta - pi/2)"
by = "10*sin(beta - pi/2) + 24*cos(beta - pi/2)"
bz = "30"
whole = "48 + 10*beta"

[answer]
P = "[0, -10, 720/whole]"
Q = "[10*cos(beta - pi/2), 10*sin(beta - pi/2), 30 - 720/whole]"

[draw]
lines = [[[-24, -10, 0], "P"], ["Q", ["bx", "by", "bz"]]]
still = [{ cylinder = [0, 0, -15, 0, 0, 45, 10] }]
trace = ["Q"]
+++

A pipe of radius 10 has the z axis for its axis. A string starts at the point $A = (-24, -10, 0)$, which is held, goes round the pipe
anticlockwise, seen from above, and ends at a point $B$, which each frame gives as $(b_x, b_y, b_z)$.

The string is pulled tight, and slides on the pipe without friction, so it takes the shortest way there is from $A$ to $B$ that goes round the pipe as many times
as it does. It is straight from $A$ to a point $P$, where it meets the pipe, and straight from a point $Q$, where it leaves
it, to $B$. Between $P$ and $Q$ it lies on the pipe, along a helix. There is no corner in it, at $P$ or at $Q$.

At the start $B = (10, 24, 30)$, and the string touches the pipe over a quarter of a turn. Then $B$ is carried anticlockwise round the pipe twice, always 26 from the axis and
30 up, and winds the string on as it goes. $P$ slides down the pipe and $Q$ goes round it. Find both.

How far the string goes round the pipe cannot be read from where its ends are: it is a quarter of a turn, or one and a quarter, or two and a quarter. That has to be followed.
