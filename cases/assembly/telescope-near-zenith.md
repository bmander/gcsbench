+++
title = "A telescope that follows a star past the zenith"
task = "move"
tags = ["revolute", "parallel", "near-singular"]
sends = ["ux", "uy", "uz"]
size = 30
frames = 40
exact = "the fork's x axis along (ux, uy, 0), and the tube on the star"
holds = [
  "at(fork, 0, 0, 0) = [0, 0, 0]",
  "along(fork, 0, 0, 1) = [0, 0, 1]",
  "at(tube, 0, 0, 0) = at(fork, 0, 0, 10)",
  "along(tube, 0, 1, 0) = along(fork, 0, 1, 0)",
  "along(tube, 1, 0, 0) = [ux, uy, uz]",
]

[let]
hour = "rad(-60 + 120*s)"
ux = "sin(hour)"
uy = "cos(hour)*sin(rad(1))"
uz = "cos(hour)*cos(rad(1))"
level = "unit([ux, uy, 0])"

[answer]
fork = "frame([0, 0, 0], level, [-y(level), x(level), 0])"
tube = "frame([0, 0, 10], [ux, uy, uz], [-y(level), x(level), 0])"

[parts]
fork = [{ cylinder = [0, 0, 0, 0, 0, 1, 5] }, { box = [-1.5, -4.5, 1, 1.5, -3.5, 11.5] }, { box = [-1.5, 3.5, 1, 1.5, 4.5, 11.5] }, { box = [3, -0.7, 1, 7, 0.7, 1.6] }]
tube = [{ cylinder = [-6, 0, 0, 14, 0, 0, 2.5] }, { cylinder = [0, -5, 0, 0, 5, 0, 0.7] }]

[draw]
floor = [[-10, -10, 0, 20, 0, 0, 0, 20, 0]]
trace = [["tube", 14, 0, 0], ["fork", 7, 0, 1]]
+++

A telescope on a fork mount, of two rigid parts.

- The **fork** turns about the z axis: its own origin is at the world's and its own z axis along the world's.
- The **tube** is hinged between the fork's arms: its own origin is at the fork's $(0, 0, 10)$, and its own y axis
  along the fork's. It looks along its own x axis.

It follows a star, whose direction $(u_x, u_y, u_z)$ is given, of length one: the tube's own x axis points along
it. The star rises in the direction of negative x, passes 1° from the zenith on the side of positive y, and goes
down toward positive x.

The tube starts with the fork's own x axis on the star's side, and never leans over backward. So as the star
passes the zenith the fork has to swing round, through nearly half a turn, most of it within a few frames.
Turned half round again, with the tube over backward, the telescope would see the star as well; it is not
asked to do that.
