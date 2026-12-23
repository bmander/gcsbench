+++
title = "Sarrus' linkage, drawn out almost straight"
task = "drag"
drag = ["top", 0, 0, 0]
tags = ["linkage", "revolute", "over-constrained", "near-singular"]
sends = ["px", "py", "pz"]
size = 50
frames = 40
exact = "every plate at the angle asin(h/30), h the height of the top"
holds = [
  "at(lower1, 0, 0, 0) = [10, 0, 0]",
  "along(lower1, 0, 1, 0) = [0, 1, 0]",
  "at(upper1, 0, 0, 0) = at(lower1, 15, 0, 0)",
  "along(upper1, 0, 1, 0) = along(lower1, 0, 1, 0)",
  "at(upper1, 15, 0, 0) = at(top, 10, 0, 0)",
  "along(upper1, 0, 1, 0) = along(top, 0, 1, 0)",
  "at(lower2, 0, 0, 0) = [0, 10, 0]",
  "along(lower2, 0, 1, 0) = [-1, 0, 0]",
  "at(upper2, 0, 0, 0) = at(lower2, 15, 0, 0)",
  "along(upper2, 0, 1, 0) = along(lower2, 0, 1, 0)",
  "at(upper2, 15, 0, 0) = at(top, 0, 10, 0)",
  "along(upper2, 0, 1, 0) = along(top, -1, 0, 0)",
]

[let]
px = "0"
py = "0"
pz = "17 - 12.9*cos(2*pi*s)"
a = "asin(pz/30)"

[answer]
lower1 = "frame([10, 0, 0], [cos(a), 0, sin(a)], [0, 1, 0])"
upper1 = "frame([10 + 15*cos(a), 0, pz/2], [-cos(a), 0, sin(a)], [0, 1, 0])"
lower2 = "frame([0, 10, 0], [0, cos(a), sin(a)], [-1, 0, 0])"
upper2 = "frame([0, 10 + 15*cos(a), pz/2], [0, -cos(a), sin(a)], [-1, 0, 0])"
top = "frame([0, 0, pz], [1, 0, 0], [0, 1, 0])"

[parts]
lower1 = [{ box = [0, -4, -0.3, 15, 4, 0.3] }, { cylinder = [0, -5, 0, 0, 5, 0, 0.7] }]
upper1 = [{ box = [0, -4, -0.3, 15, 4, 0.3] }, { cylinder = [0, -5, 0, 0, 5, 0, 0.7] }]
lower2 = [{ box = [0, -4, -0.3, 15, 4, 0.3] }, { cylinder = [0, -5, 0, 0, 5, 0, 0.7] }]
upper2 = [{ box = [0, -4, -0.3, 15, 4, 0.3] }, { cylinder = [0, -5, 0, 0, 5, 0, 0.7] }]
top = [{ box = [-9, -9, -0.4, 9, 9, 0.4] }, { cylinder = [10, -5, 0, 10, 5, 0, 0.7] }, { cylinder = [-5, 10, 0, 5, 10, 0, 0.7] }]

[draw]
floor = [[-10, -10, 0, 20, 0, 0, 0, 20, 0]]
trace = [["top", 0, 0, 0], ["upper1", 0, 0, 0]]
+++

Sarrus' linkage lifts a plate straight up with nothing but hinges. Two pairs of plates join the ground to the
**top**, one pair on each of two sides that are square to each other: five rigid parts and six hinges.

- **lower1** is hinged to the ground at $(10, 0, 0)$, about the y direction. The hinge is at its own origin, along its
  own y axis.
- **upper1** is hinged to it at the lower one's $(15, 0, 0)$, by its own origin, and by its own $(15, 0, 0)$ to the
  top's $(10, 0, 0)$. All the hinges of this pair are along the parts' own y axes, the top's included.
- **lower2** is hinged to the ground at $(0, 10, 0)$, its own y axis along the world's $(-1, 0, 0)$.
- **upper2** is hinged to it in the same way as the first pair, and by its own $(15, 0, 0)$ to the top's $(0, 10, 0)$,
  its own y axis along the top's $(-1, 0, 0)$.

Each hinge holds the parts along its axis too.

A pointer pulls the top's origin straight up the z axis, from a height of 4.1 to 29.9 and back. Each frame
gives its place, $(p_x, p_y, p_z)$. At the top of its way each pair is almost straight, 30 being all its
length, and it must fold outward again, as it began.

Counted, five parts and six hinges have $30 - 30 = 0$ freedoms. The top moves because the two pairs both hold it
from turning about the z axis: one statement of the thirty is spare.
