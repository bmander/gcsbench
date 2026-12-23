+++
title = "Bennett's linkage, which ought not to move"
task = "move"
tags = ["linkage", "revolute", "over-constrained", "theorem"]
sends = ["t"]
size = 40
frames = 36
exact = "tan(t/2) tan(u/2) = sin 60° / sin 30°, u the coupler's turn on the crank"
tex = '\tan\frac{t}{2}\,\tan\frac{u}{2} = \frac{\sin 60^\circ}{\sin 30^\circ} = \sqrt3'
holds = [
  "at(crank, 0, 0, 0) = [0, 0, 0]",
  "along(crank, 0, 0, 1) = [0, 0, 1]",
  "along(crank, 1, 0, 0) = [cos(t), sin(t), 0]",
  "at(coupler, 0, 0, 0) = at(crank, 10, 0, 0)",
  "along(coupler, 0, 0, 1) = along(crank, 0, -1/2, sqrt(3)/2)",
  "at(follower, 0, 0, 0) = at(coupler, 20, 0, 0)",
  "along(follower, 0, 0, 1) = along(coupler, 0, -1, 0)",
  "at(follower, 10, 0, 0) = [-20, 0, 0]",
  "along(follower, 0, -1/2, sqrt(3)/2) = [0, 1, 0]",
]

[let]
t = "pi/2 + 2*pi*s"
u = "2*atan2(sqrt(3)*cos(t/2), sin(t/2))"

[answer]
crank = "frame([0, 0, 0], [cos(t), sin(t), 0], [-sin(t), cos(t), 0])"
coupler = "frame(at(crank, 10, 0, 0), along(crank, cos(u), sin(u)*sqrt(3)/2, sin(u)/2), along(crank, -sin(u), cos(u)*sqrt(3)/2, cos(u)/2))"
follower = "frame(at(coupler, 20, 0, 0), along(coupler, cos(t), 0, -sin(t)), along(coupler, sin(t), 0, cos(t)))"

[parts]
crank = [{ box = [0, -0.6, -0.6, 10, 0.6, 0.6] }, { cylinder = [0, 0, -2.5, 0, 0, 2.5, 1.1] }]
coupler = [{ box = [0, -0.6, -0.6, 20, 0.6, 0.6] }, { cylinder = [0, 0, -2.5, 0, 0, 2.5, 1.1] }]
follower = [{ box = [0, -0.6, -0.6, 10, 0.6, 0.6] }, { cylinder = [0, 0, -2.5, 0, 0, 2.5, 1.1] }, { cylinder = [10, 1.25, -2.1651, 10, -1.25, 2.1651, 1.1] }]

[draw]
floor = [[-24, -4, -3, 28, 0, 0, 0, 8, 0]]
trace = [["coupler", 10, 0, 0], ["follower", 0, 0, 0]]
+++

Four hinges in a ring whose axes are neither parallel nor meet in a point. The ground is one of the four links, and
the others are rigid parts.

- The **crank** is hinged to the ground at the origin, about the z axis. The hinge is at its own origin, about
  its own z axis. Its far hinge is at $(10, 0, 0)$, about the direction $(0, -\tfrac12, \tfrac{\sqrt3}{2})$: the two
  axes are 10 apart and 30° out of parallel.
- The **coupler** has that hinge at its own origin, about its own z axis, and its far one at $(20, 0, 0)$, about
  $(0, -1, 0)$: 20 apart, and square to each other.
- The **follower** has that one at its own origin, about its own z axis, and its far one at $(10, 0, 0)$, about
  $(0, -\tfrac12, \tfrac{\sqrt3}{2})$, like the crank. It is hinged there to the ground, at $(-20, 0, 0)$ about the
  y axis.

A hinge holds the two parts along its axis too, and the directions given agree in sense.

The crank stands at the angle $t$, in radians, right-handed about z, with its own x axis along the
world's at $t = 0$, and $t$ runs from $\pi/2$ through a whole turn.

Counted, three parts and four hinges have $18 - 20 = -2$ freedoms, and four hinges placed anyhow lock solid. These
turn because the distances are in proportion to the sines of the angles, $10 : 20 = \sin 30° : \sin 90°$, which is
Bennett's discovery.
