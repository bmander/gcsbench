+++
title = "A desk lamp, dragged by its bulb"
task = "drag"
drag = ["head", 6, 0, -2]
tags = ["linkage", "revolute", "parallelogram", "over-constrained"]
sends = ["px", "py", "pz"]
size = 45
frames = 40
exact = "the elbow the apex of an isosceles triangle with sides 20, and the head level"
holds = [
  "at(arm, 0, 0, 0) = [0, 0, 0]",
  "along(arm, 0, 1, 0) = [0, 1, 0]",
  "at(stay, 0, 0, 0) = [-4, 0, 0]",
  "along(stay, 0, 1, 0) = [0, 1, 0]",
  "at(elbow, 0, 0, 0) = at(arm, 20, 0, 0)",
  "along(elbow, 0, 1, 0) = along(arm, 0, 1, 0)",
  "at(elbow, -4, 0, 0) = at(stay, 20, 0, 0)",
  "along(elbow, 0, 1, 0) = along(stay, 0, 1, 0)",
  "at(boom, 0, 0, 0) = at(elbow, 0, 0, 0)",
  "along(boom, 0, 1, 0) = along(elbow, 0, 1, 0)",
  "at(link, 0, 0, 0) = at(elbow, 0, 0, 4)",
  "along(link, 0, 1, 0) = along(elbow, 0, 1, 0)",
  "at(head, 0, 0, 0) = at(boom, 20, 0, 0)",
  "along(head, 0, 1, 0) = along(boom, 0, 1, 0)",
  "at(head, 0, 0, 4) = at(link, 20, 0, 0)",
  "along(head, 0, 1, 0) = along(link, 0, 1, 0)",
]

[let]
px = "24 + 8*cos(2*pi*s)"
py = "0"
pz = "12 + 8*sin(2*pi*s)"
bend = "apex([0, 0], [px - 6, pz + 2], 20, 20)"
E = ["x(bend)", 0, "y(bend)"]
H = ["px - 6", 0, "pz + 2"]
hinge = "[0, 1, 0]"

[answer]
arm = "frame([0, 0, 0], unit(E), hinge)"
stay = "frame([-4, 0, 0], unit(E), hinge)"
elbow = "frame(E, [1, 0, 0], hinge)"
boom = "frame(E, unit(H - E), hinge)"
link = "frame(E + [0, 0, 4], unit(H - E), hinge)"
head = "frame(H, [1, 0, 0], hinge)"

[parts]
arm = [{ box = [-1, -1, -0.6, 21, -0.4, 0.6] }]
stay = [{ box = [-1, -1, -0.6, 21, -0.4, 0.6] }]
elbow = [{ box = [-5, -0.4, -1, 1, 0.4, 1] }, { box = [-1, -0.4, -1, 1, 0.4, 5] }]
boom = [{ box = [-1, 0.4, -0.6, 21, 1, 0.6] }]
link = [{ box = [-1, 0.4, -0.6, 21, 1, 0.6] }]
head = [{ box = [-1, -0.4, -1, 1, 0.4, 5] }, { cylinder = [6, 0, -1, 6, 0, 2, 3] }, { cylinder = [6, 0, -2, 6, 0, -1, 1.2] }, { box = [0, -0.4, -0.4, 4, 0.4, 0.4] }]

[draw]
floor = [[-10, -8, -2, 44, 0, 0, 0, 16, 0]]
trace = [["head", 6, 0, -2], ["elbow", 0, 0, 0]]
+++

A balanced desk lamp: six rigid parts and eight hinges, every hinge about the y direction. Two
parallelograms, one above the other, keep its head level however it is moved.

- The **arm** and the **stay** stand on the desk, hinged at $(0, 0, 0)$ and $(-4, 0, 0)$. Each has its hinge
  there at its own origin, and is 20 long along its own x axis.
- The **elbow** is a plate. Its own origin is hinged to the arm's far end, $(20, 0, 0)$ of the arm, and its
  point $(-4, 0, 0)$ to the stay's far end, $(20, 0, 0)$ of the stay.
- The **boom** is hinged by its own origin to the elbow's origin, and the **link** by its own origin to
  the elbow's point $(0, 0, 4)$. Each is 20 long along its own x axis.
- The **head** is hinged by its own origin to the boom's far end and by its point $(0, 0, 4)$ to the
  link's far end.

Every part's own y axis is its hinges', along the world's, and all the points named lie in the plane
$y = 0$, where the hinges hold them.

A pointer pulls the bulb, the point $(6, 0, -2)$ of the head, once round the circle of radius 8 about
$(24, 0, 12)$ in the plane $y = 0$, starting from $(32, 0, 12)$ and going up first. Each frame gives the pointer's
place, $(p_x, p_y, p_z)$. It is always in reach, so the bulb should be where the pointer is.

The lamp starts, and stays, with the elbow above the way from the desk's hinge to the head, the elbow
and the head level, and each parallelogram open: the arm and the stay are parallel, and so are the boom
and the link. A parallelogram can also fold across itself, with every rod its own length; that is not
the lamp anyone is dragging.
