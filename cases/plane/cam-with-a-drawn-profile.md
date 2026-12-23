+++
title = "A roller carried round a cam drawn freehand"
task = "move"
tags = ["NURBS curve", "tangent", "circle"]
sends = ["theta"]
size = 80
frames = 48
exact = "the roller's center is a radius out along the normal at T"
holds = [
  "dist(F, nearest(cam, F)) = 8",
  "nearest(cam, T) = T",
  "dist(F, T) = 8",
  "cross([cos(theta), sin(theta)], F) = 0",
]

[let]
contact = "curve(cam, 5.8*s)"
out = "-turn90(tangent(cam, contact))"
theta = "atan2(y(contact + out*8), x(contact + out*8)) % (2*pi)"

[shapes.cam]
degree = 3
poles = [[40, 0], [40, 16], [24, 36], [-10, 38], [-34, 14], [-28, -20], [4, -36], [40, -16], [40, 0]]
weights = [1, 1, 1, 1.5, 1, 1, 0.5, 1, 1]
knots = [0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 6, 6, 6]

[answer]
T = "contact"
F = "contact + out*8"

[draw]
circles = [["F", 8]]
lines = [[[0, 0], "F"], ["F", "T"]]
trace = ["F"]
+++

A cam is held, the way one is laid out on a drawing board, and its follower is carried round it. The cam's outline is
one closed cubic NURBS curve. Its poles are $(40, 0)$, $(40, 16)$, $(24, 36)$, $(-10, 38)$, $(-34, 14)$, $(-28, -20)$,
$(4, -36)$, $(40, -16)$ and $(40, 0)$ again; the fourth has the weight 1.5, the seventh 0.5, and the others 1. Its
knots are 0, 1, 2, 3, 4, 5 and 6, the first and the last four times each.

A roller of radius 8 rests on the outside of the cam, touching it at $T$. Its center $F$ lies on the ray from the origin
at the angle $\theta$ to the positive x axis. The angle is given each frame, and goes most of the way round, from 0 to about
347°.
