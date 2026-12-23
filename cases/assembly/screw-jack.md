+++
title = "A scissor jack, wound up four turns"
task = "move"
tags = ["screw", "revolute", "prismatic"]
sends = ["t"]
size = 120
frames = 60
exact = "each nut goes 10 a turn, and the arms are 60 long"
tex = "h = 2\\sqrt{60^2 - x^2}"
holds = [
  "along(screw, 1, 0, 0) = [1, 0, 0]",
  "along(screw, 0, 1, 0) = [0, cos(t), sin(t)]",
  "along(right, 1, 0, 0) = [1, 0, 0]",
  "along(right, 0, 1, 0) = [0, 1, 0]",
  "along(left, 1, 0, 0) = [1, 0, 0]",
  "along(left, 0, 1, 0) = [0, 1, 0]",
  "along(head, 1, 0, 0) = [1, 0, 0]",
  "along(head, 0, 1, 0) = [0, 1, 0]",
  "[x(at(head, 0, 0, 0)), y(at(head, 0, 0, 0))] = [0, 0]",
  "at(right, 0, 0, 0) = at(screw, 52 - 10*t/(2*pi), 0, 0)",
  "at(left, 0, 0, 0) = at(screw, 10*t/(2*pi) - 52, 0, 0)",
  "len(at(right, 0, 0, 0)) = 60",
  "len(at(left, 0, 0, 0)) = 60",
  "dist(at(right, 0, 0, 0), at(head, 0, 0, 0)) = 60",
  "dist(at(left, 0, 0, 0), at(head, 0, 0, 0)) = 60",
]

[let]
t = "8*pi*s"
x0 = "52 - 40*s"
h = "sqrt(3600 - x0**2)"

[answer]
screw = "frame([0, 0, h], [1, 0, 0], [0, cos(t), sin(t)])"
right = "frame([x0, 0, h], [1, 0, 0], [0, 1, 0])"
left = "frame([-x0, 0, h], [1, 0, 0], [0, 1, 0])"
head = "frame([0, 0, 2*h], [1, 0, 0], [0, 1, 0])"

[parts]
screw = [{ cylinder = [-66, 0, 0, 74, 0, 0, 2.5] }, { box = [74, -2, -12, 78, 2, 12] }]
right = [{ box = [-5, -6, -5, 5, 6, 5] }]
left = [{ box = [-5, -6, -5, 5, 6, 5] }]
head = [{ box = [-14, -8, 0, 14, 8, 5] }]

[draw]
lines = [[[0, 0, 0], ["right", 0, 0, 0]], [[0, 0, 0], ["left", 0, 0, 0]], [["right", 0, 0, 0], ["head", 0, 0, 0]], [["left", 0, 0, 0], ["head", 0, 0, 0]]]
trace = [["head", 0, 0, 0]]
+++

A scissor jack in four rigid parts, joined by four arms. It stands on the origin and works in the plane $y = 0$.

- The **screw** lies level, its own x axis along the world's, and turns about it.
- The **right** nut and the **left** nut run on the screw, their own origins on its axis, right at positive x and left at
  negative. They never turn: their own axes stay parallel to the world's. The screw has a pitch of 10. Its thread is
  opposite on the two halves, so that when it turns by a positive angle, right-handed about its x axis, both nuts come in,
  10 for each full turn. At the start its own axes are along the world's, and each nut is 52 from the screw's own origin.
- The **head** goes straight up and down over the origin, its own origin on the z axis and its own axes parallel to the world's.

Four arms, each 60 long between pins, are hinged at their ends: from the world's origin to the origins of both nuts, and
from there to the origin of the head. The nuts are above the ground, and the head above the nuts.

The screw is driven through the angle $t$, from 0 to four turns. Find the four parts.
