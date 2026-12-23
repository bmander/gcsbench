+++
title = "A six-axis arm whose wrist passes close to straight"
task = "move"
tags = ["mechanism", "hinge", "robot", "near-singular"]
sends = ["py"]
size = 150
frames = 60
exact = "the elbow from a triangle, and the wrist's middle axis square to the forearm and to the tool"
holds = [
  "at(turret, 0, 0, 0) = [0, 0, 0]",
  "along(turret, 0, 0, 1) = [0, 0, 1]",
  "at(upper, 0, 0, 0) = at(turret, 0, 0, 40)",
  "along(upper, 0, 1, 0) = along(turret, 0, 1, 0)",
  "at(fore, 0, 0, 0) = at(upper, 50, 0, 0)",
  "along(fore, 0, 1, 0) = along(upper, 0, 1, 0)",
  "at(roll, 0, 0, 0) = at(fore, 50, 0, 0)",
  "along(roll, 1, 0, 0) = along(fore, 1, 0, 0)",
  "at(pitch, 0, 0, 0) = at(roll, 0, 0, 0)",
  "along(pitch, 0, 1, 0) = along(roll, 0, 1, 0)",
  "at(tool, 0, 0, 0) = at(pitch, 0, 0, 0)",
  "along(tool, 1, 0, 0) = along(pitch, 1, 0, 0)",
  "at(tool, 0, 0, 0) = [80, py, 44]",
  "along(tool, 1, 0, 0) = [0.8, 0, -0.6]",
  "along(tool, 0, 1, 0) = [0, 1, 0]",
]

[let]
py = "-40 + 80*s"
wrist = "[80, py, 44]"
out = "[80, py, 0]/hypot(80, py)"
left = "cross([0, 0, 1], out)"
bent = "apex([0, 0], [hypot(80, py), 4], 50, 50)"
elbow = "[0, 0, 40] + x(bent)*out + y(bent)*[0, 0, 1]"
fx = "(wrist - elbow)/50"
aim = [0.8, 0, -0.6]
pin = "unit(cross(fx, aim))"

[answer]
turret = "frame([0, 0, 0], out, left)"
upper = "frame([0, 0, 40], (elbow - [0, 0, 40])/50, left)"
fore = "frame(elbow, fx, left)"
roll = "frame(wrist, fx, pin)"
pitch = "frame(wrist, aim, pin)"
tool = "frame(wrist, aim, [0, 1, 0])"

[parts]
turret = [{ cylinder = [0, 0, 0, 0, 0, 34, 10] }, { box = [-5, -9, 34, 5, -5, 45] }, { box = [-5, 5, 34, 5, 9, 45] }]
upper = [{ box = [-4, -4.5, -4, 54, 4.5, 4] }]
fore = [{ box = [-4, -3, -3, 40, 3, 3] }]
roll = [{ cylinder = [-9, 0, 0, -6, 0, 0, 5] }, { box = [-6, -6, -1.5, 2, -4, 1.5] }, { box = [-6, 4, -1.5, 2, 6, 1.5] }]
pitch = [{ cylinder = [0, -4, 0, 0, 4, 0, 1.5] }, { cylinder = [0, 0, 0, 8, 0, 0, 2.5] }]
tool = [{ box = [8, -5, -1, 20, 5, 1] }]

[draw]
lines = [[[80, -40, 44], [80, 40, 44]]]
+++

A robot's arm is six parts in a chain, each hinged to the one before. Lengths and axes are given in each part's own frame.

- The **turret** turns on the ground about the z axis, its origin at the world's.
- The **upper** arm is hinged to the turret at $(0, 0, 40)$. Both parts' y axes are along the hinge.
- The **fore**arm is hinged to the end of the upper arm, at $(50, 0, 0)$, about the y axis of both.
- The **roll** is the first part of the wrist. It turns on the end of the forearm, at $(50, 0, 0)$, about the x axis of both.
- The **pitch** is hinged to the roll about the y axis of both, and their origins are at the same point.
- The **tool** turns on the pitch about the x axis of both, and its origin is there too.

The tool is carried along a straight line without being turned. Its origin is at $(80, p_y, 44)$, its x axis is along $(0.8, 0, -0.6)$ and
its y axis along the world's. Each frame gives $p_y$, from $-40$ to $40$. Find where all six parts stand. The elbow, where the upper arm meets the forearm, is above the line from the shoulder to
the wrist. At the start the roll's y axis points up, near enough.

Half way along, the forearm comes within three degrees of pointing the same way as the tool. The first and last axes of the wrist are then all
but in line, where turning one back and the other forward does nothing, and the wrist has to whip round through
almost half a turn while the tool moves by a few units. Every robot's controller has to deal with this. There is one motion that goes on without a jump, and it is this one.
