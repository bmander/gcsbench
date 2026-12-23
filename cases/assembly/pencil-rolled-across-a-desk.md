+++
title = "A hexagonal pencil, rolled over its edges"
task = "move"
tags = ["contact", "intermittent", "no slip"]
sends = ["t"]
size = 80
frames = 60
exact = "it turns about one edge until the next comes down, and then about that"
holds = [
  "along(pencil, 0, 1, 0) = [0, 1, 0]",
  "along(pencil, 0, 0, 1) = [sin(t), 0, cos(t)]",
  "y(at(pencil, 0, 0, 0)) = 0",
  "z(at(pencil, 10*cos({i}*pi/3), 0, 10*sin({i}*pi/3))) >= 0",
  "at(pencil, turn([5, 0, -5*sqrt(3)], [0, 1, 0], -k*pi/3)) = [5 + 10*k, 0, 0]",
]

[repeat]
i = 6

[let]
t = "2.5*pi*s"
# how many edges it has gone over, and how far it has turned about the one it is on
k = "(t - t%(pi/3))/(pi/3)"
u = "t - k*pi/3"

[answer]
pencil = "frame([5 + 10*k, 0, 0] + turn([-5, 0, 5*sqrt(3)], [0, 1, 0], u), [cos(t), 0, -sin(t)], [0, 1, 0])"

[parts]
pencil = [{ cylinder = [0, -28, 0, 0, 24, 0, 8.6] }, { cone = [0, 24, 0, 0, 40, 0, 8.6] }, { box = [-5, -28, 8, 5, 24, 8.6602540378] }, { box = [-5, -28, -8.6602540378, 5, 24, -8] }]

[draw]
floor = [[-15, -35, 0, 110, 0, 0, 0, 80, 0]]
trace = [["pencil", 0, 0, 0]]
+++

A pencil lies on a desk, $z = 0$. Its section is a regular hexagon with sides 10 long, and it lies along the y axis: its own origin is in the middle of
it, and in its own frame its six long edges run parallel to the y axis through the points

$(\pm 10, 0, 0)$ and $(\pm 5, 0, \pm 5\sqrt3)$.

At the start it lies on a face, with its own origin at $(0, 0, 5\sqrt3)$ and its own axes along the world's.

It is rolled toward positive x. Each frame gives the angle $t$ it has turned through, from 0 to $450°$, always the same way: its own z axis tips toward positive x.
It never leaves the desk, never goes into it, and never slides on it. So it turns about the edge it stands on, until the next edge comes down
beside it, and from then on about that one.

Its own origin goes along in arcs, 10 further with each face, and stays in the plane $y = 0$. Find where the pencil stands. Which edge it stands on changes seven
times, and is for the solver to find from its shape and from the way it has come.
