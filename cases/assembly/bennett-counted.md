+++
title = "What Bennett's linkage leaves free"
task = "diagnose"
tags = ["linkage", "revolute", "over-constrained", "theorem"]
size = 40
exact = "twenty statements of rank 17 on three parts"

[diagnosis]
freedoms = 1
redundant = true
conflict = false

[let]
t = "pi/2"
u = "2*atan2(sqrt(3)*cos(t/2), sin(t/2))"

[start]
crank = "frame([0, 0, 0], [cos(t), sin(t), 0], [-sin(t), cos(t), 0])"
coupler = "frame(at(crank, 10, 0, 0), along(crank, cos(u), sin(u)*sqrt(3)/2, sin(u)/2), along(crank, -sin(u), cos(u)*sqrt(3)/2, cos(u)/2))"
follower = "frame(at(coupler, 20, 0, 0), along(coupler, cos(t), 0, -sin(t)), along(coupler, sin(t), 0, cos(t)))"

[parts]
crank = [{ box = [0, -0.6, -0.6, 10, 0.6, 0.6] }, { cylinder = [0, 0, -2.5, 0, 0, 2.5, 1.1] }]
coupler = [{ box = [0, -0.6, -0.6, 20, 0.6, 0.6] }, { cylinder = [0, 0, -2.5, 0, 0, 2.5, 1.1] }]
follower = [{ box = [0, -0.6, -0.6, 10, 0.6, 0.6] }, { cylinder = [0, 0, -2.5, 0, 0, 2.5, 1.1] }, { cylinder = [10, 1.25, -2.1651, 10, -1.25, 2.1651, 1.1] }]

[draw]
floor = [[-24, -4, -3, 28, 0, 0, 0, 8, 0]]
+++

The linkage of "Bennett's linkage, which ought not to move", with nothing driven.

- The **crank** is hinged to the ground at the origin, about the z axis, by its own origin and z axis. Its far hinge is
  at $(10, 0, 0)$, about the direction $(0, -\tfrac12, \tfrac{\sqrt3}{2})$.
- The **coupler** has that hinge at its own origin, about its own z axis, and its far one at $(20, 0, 0)$, about
  $(0, -1, 0)$.
- The **follower** has that one at its own origin, about its own z axis, and its far one at $(10, 0, 0)$, about
  $(0, -\tfrac12, \tfrac{\sqrt3}{2})$. It is hinged there to the ground, at $(-20, 0, 0)$ about the y axis.

The start is a true position. Each hinge says five things, and three parts have eighteen numbers: $18 - 20 = -2$.
The linkage nevertheless has one freedom. It says more than it needs to, and nothing in it conflicts.
