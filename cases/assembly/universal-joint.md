+++
title = "A universal joint, its shafts at 35°"
task = "move"
tags = ["linkage", "revolute", "spherical", "over-constrained"]
sends = ["t"]
size = 30
frames = 36
exact = "tan φ = tan t / cos 35°"
tex = '\tan\varphi = \tan t / \cos 35^\circ'
holds = [
  "at(input, 0, 0, 0) = [0, 0, 0]",
  "along(input, 1, 0, 0) = [1, 0, 0]",
  "along(input, 0, 1, 0) = [0, cos(t), sin(t)]",
  "at(spider, 0, 0, 0) = [0, 0, 0]",
  "along(spider, 1, 0, 0) = along(input, 0, 1, 0)",
  "at(output, 0, 0, 0) = [0, 0, 0]",
  "along(output, 1, 0, 0) = [cos(rad(35)), sin(rad(35)), 0]",
  "along(output, 0, 1, 0) = along(spider, 0, 1, 0)",
]

[let]
t = "2*pi*s"
shaft = ["cos(rad(35))", "sin(rad(35))", 0]
arm = [0, "cos(t)", "sin(t)"]
other = "unit(cross(shaft, arm))"

[answer]
input = "frame([0, 0, 0], [1, 0, 0], arm)"
spider = "frame([0, 0, 0], arm, other)"
output = "frame([0, 0, 0], shaft, other)"

[parts]
input = [{ cylinder = [-15, 0, 0, -6, 0, 0, 1.5] }, { box = [-7, -6, -1, -6, 6, 1] }, { box = [-7, 4.5, -1, 1, 6, 1] }, { box = [-7, -6, -1, 1, -4.5, 1] }]
spider = [{ cylinder = [-6.5, 0, 0, 6.5, 0, 0, 0.7] }, { cylinder = [0, -6.5, 0, 0, 6.5, 0, 0.7] }]
output = [{ cylinder = [6, 0, 0, 15, 0, 0, 1.5] }, { box = [6, -6, -1, 7, 6, 1] }, { box = [-1, 4.5, -1, 7, 6, 1] }, { box = [-1, -6, -1, 7, -4.5, 1] }]

[draw]
trace = [["input", 0, 6.5, 0], ["output", 0, 6.5, 0]]
+++

Hooke's joint: two shafts whose axes meet at the origin at 35°, and a cross-shaped spider between them.

- The **input** shaft turns about the x axis, its own x axis on it. Its yoke holds one arm of the
  spider along its own y axis.
- The **spider**, the cross between them, has two arms, along its own x and y axes. The arm along x turns in the input's yoke
  and the arm along y in the output's.
- The **output** shaft turns about the axis through the origin along $(\cos 35°, \sin 35°, 0)$, its
  own x axis on it, pointing the same way. Its yoke holds the spider's other arm along its own y axis.

Every axis is held along its length, so all three parts have their own origin at the world's.

The input stands at the angle $t$, in radians, right-handed about the x axis, with its own y axis along
the world's at $t = 0$, and $t$ runs from 0 to $2\pi$. The output starts with its own y axis along the
world's z axis, and turns once with the input, now ahead of it and now behind:
$\tan\varphi = \tan t / \cos 35°$, with each angle measured from its own start.

As in the slider-crank, the four hinges hold more than the motion needs, and agree because all four
axes pass through one point.
