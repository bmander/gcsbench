+++
title = "A follower in the groove of a barrel cam"
task = "move"
tags = ["NURBS curve", "point on curve", "revolute", "prismatic", "cam"]
sends = ["theta"]
size = 80
frames = 48
exact = "the groove's height at the angle −θ round the drum"
holds = [
  "at(drum, 0, 0, 0) = [0, 0, 0]",
  "along(drum, 0, 0, 1) = [0, 0, 1]",
  "along(drum, 1, 0, 0) = [cos(theta), sin(theta), 0]",
  "along(slide, 1, 0, 0) = [1, 0, 0]",
  "along(slide, 0, 0, 1) = [0, 0, 1]",
  "x(at(slide, 0, 0, 0)) = 20",
  "y(at(slide, 0, 0, 0)) = 0",
  "nearest(groove, into(drum, at(slide, 0, 0, 0))) = into(drum, at(slide, 0, 0, 0))",
]

[shapes.groove]
degree = 2
poles = [[20, 0, 15], [20, 20, 30], [0, 20, 45], [-20, 20, 37.5], [-20, 0, 30], [-20, -20, 20], [0, -20, 10], [20, -20, 12.5], [20, 0, 15]]
weights = [1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1]
knots = [0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 4]
on = "drum"

[let]
pin = "curve(groove, 3.95*s)"
theta = "-(atan2(y(pin), x(pin)) % (2*pi))"

[answer]
drum = "frame([0, 0, 0], [cos(theta), sin(theta), 0], [-sin(theta), cos(theta), 0])"
slide = "frame([20, 0, z(pin)], [1, 0, 0], [0, 1, 0])"

[parts]
drum = [{ cylinder = [0, 0, 0, 0, 0, 60, 19.5] }, { cylinder = [0, 0, -8, 0, 0, 0, 5] }]
slide = [{ cylinder = [0, 0, 0, 10, 0, 0, 2] }, { box = [10, -5, -5, 18, 5, 5] }]

[draw]
lines = [[[34, 0, 0], [34, 0, 60]]]
trace = [["slide", 0, 0, 0]]
+++

A barrel cam, of two rigid parts.

- The **drum** turns about the z axis: its own origin is at the world's, and its own z axis along the world's.
- The **slide** moves up and down beside it and never turns: its own axes stay parallel to the world's, and its own
  origin, the end of its pin, stays on the line $x = 20$, $y = 0$.

A groove runs once round the drum, and the end of the pin rides in it. The groove is a closed quadratic NURBS curve in the drum's own
frame, which lies on the cylinder of radius 20. Its poles are $(20, 0, 15)$, $(20, 20, 30)$, $(0, 20, 45)$, $(-20, 20, 37.5)$,
$(-20, 0, 30)$, $(-20, -20, 20)$, $(0, -20, 10)$, $(20, -20, 12.5)$ and $(20, 0, 15)$ again, with the weights 1 and $\sqrt{1/2}$
by turns. Its knots are 0 and 4, three times each, and 1, 2 and 3, twice each.

The angle $\theta$ of the drum, from the world's x axis to its own, is given each frame, and runs from 0 to about −356°.
