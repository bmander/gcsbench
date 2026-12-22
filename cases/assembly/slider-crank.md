+++
title = "A crank, a rod and a piston"
task = "move"
tags = ["linkage", "revolute", "prismatic", "over-constrained"]
sends = ["t"]
size = 40
frames = 36
exact = "piston at 10 cos t + √(30² − 10² sin² t)"
tex = '10\cos t + \sqrt{30^2 - 10^2\sin^2 t}'
holds = [
  "at(crank, 0, 0, 0) = [0, 0, 0]",
  "along(crank, 0, 0, 1) = [0, 0, 1]",
  "along(crank, 1, 0, 0) = [cos(t), sin(t), 0]",
  "at(rod, 0, 0, 0) = at(crank, 10, 0, 0)",
  "along(rod, 0, 0, 1) = along(crank, 0, 0, 1)",
  "at(rod, 30, 0, 0) = at(piston, 0, 0, 0)",
  "along(rod, 0, 0, 1) = along(piston, 0, 0, 1)",
  "along(piston, 1, 0, 0) = [1, 0, 0]",
  "[y(at(piston, 0, 0, 0)), z(at(piston, 0, 0, 0))] = [0, 0]",
]

[let]
t = "2*pi*s"
pin = ["10*cos(t)", "10*sin(t)", 0]
wrist = ["10*cos(t) + sqrt(900 - 100*sin(t)**2)", 0, 0]
way = "(wrist - pin)/30"

[answer]
crank = "frame([0, 0, 0], [cos(t), sin(t), 0], [-sin(t), cos(t), 0])"
rod = "frame(pin, way, [-y(way), x(way), 0])"
piston = "frame(wrist, [1, 0, 0], [0, 1, 0])"

[parts]
crank = [{ cylinder = [0, 0, -8, 0, 0, 0, 3] }, { box = [-2, -2, -4, 12, 2, -2] }, { cylinder = [10, 0, -4, 10, 0, 2, 1.5] }]
rod = [{ box = [0, -1.2, -1, 30, 1.2, 1] }, { cylinder = [0, 0, -1.5, 0, 0, 1.5, 2.5] }, { cylinder = [30, 0, -1.5, 30, 0, 1.5, 2.2] }]
piston = [{ cylinder = [-1, 0, 0, 9, 0, 0, 5] }, { cylinder = [0, 0, -4, 0, 0, 4, 1.2] }]

[draw]
floor = [[-14, -7, -9, 66, 0, 0, 0, 14, 0]]
trace = [["rod", 15, 0, 0]]
+++

Three rigid parts, each with its own frame.

- The **crank** turns about the z axis through the origin, its own z axis on it. Its pin is at
  $(10, 0, 0)$ in its own frame, parallel to its axis.
- The **rod** has one eye at its own origin and the other at $(30, 0, 0)$, both bored along its own z
  axis. The first turns on the crank's pin, the second on the piston's.
- The **piston** slides along the x axis: its own x axis lies on it, pointing the same way, and does not
  turn about it. Its pin is at its own origin, along its own z axis.

All three pins are held along their length as well, as a hinge is: the origins named above
lie in the plane $z = 0$.

The crank stands at the angle $t$, in radians, right-handed about z, with its own x axis along the
world's at $t = 0$, and $t$ runs from 0 to $2\pi$. The piston stays on the positive side.

Four joints between four bodies in a loop hold more than the motion needs: counted, they leave
$18 - 5 - 5 - 5 - 5 = -2$ freedoms, and yet the crank turns, because its axes are parallel. A solver
has to see that the extra statements agree.
