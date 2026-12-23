+++
title = "A crane's trolley, dragged past both its stops"
task = "drag"
drag = "trolley"
tags = ["limit", "revolute", "prismatic"]
sends = ["px", "py", "pz"]
size = 100
frames = 48
exact = "the trolley is as near the pointer as its stops, at 15 and 50, let it be"
holds = [
  "at(jib, 0, 0, 0) = [0, 0, 60]",
  "along(jib, 0, 0, 1) = [0, 0, 1]",
  "along(trolley, 1, 0, 0) = along(jib, 1, 0, 0)",
  "along(trolley, 0, 0, 1) = [0, 0, 1]",
  "y(into(jib, at(trolley, 0, 0, 0))) = 0",
  "z(into(jib, at(trolley, 0, 0, 0))) = 0",
  "x(into(jib, at(trolley, 0, 0, 0))) >= 15",
  "50 >= x(into(jib, at(trolley, 0, 0, 0)))",
]

[let]
px = "32 - 26*cos(2*pi*s + 1.2)"
py = "26*sin(2*pi*s + 1.2)"
pz = "60"
far = "hypot(px, py)"
way = "[px/far, py/far, 0]"

[answer]
jib = "frame([0, 0, 60], way, cross([0, 0, 1], way))"
trolley = "frame([0, 0, 60] + min(50, max(15, far))*way, way, cross([0, 0, 1], way))"

[parts]
jib = [{ box = [-24, -3, 3, 62, 3, 7] }, { box = [-24, -5, -5, -14, 5, 3] }]
trolley = [{ box = [-4, -4, -2, 4, 4, 3] }, { cylinder = [0, 0, -30, 0, 0, -2, 0.6] }, { box = [-3, -3, -36, 3, 3, -30] }]

[draw]
lines = [[[0, 0, 0], [0, 0, 60]]]
trace = [["trolley", 0, 0, 0]]
floor = [[-60, -60, 0, 120, 0, 0, 0, 120, 0]]
+++

A tower crane in two rigid parts.

- The **jib** turns about the z axis, level. Its own origin stays at $(0, 0, 60)$ and its own z axis upright.
- The **trolley** slides along the jib, its own origin on the jib's x axis and its own axes parallel to the jib's. Stops keep it no nearer
  than 15 to the jib's own origin, and no farther than 50, on the side of positive x.

The trolley is dragged by its own origin. Each frame gives the pointer's place, $(p_x, p_y, p_z)$, at the height of the jib. The pointer goes
once round, anticlockwise as the page shows it, nearer than 15 to the crane's axis at one side and farther than 50 at
the other. Where the pointer passes a stop, the trolley waits at the stop, as near the pointer as it can be: the jib
still points at it. Everywhere else the trolley is at the pointer.
