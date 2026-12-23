+++
title = "A profile given a larger area"
task = "edit"
tags = ["area", "arc", "tangent"]
sends = ["area"]
size = 100
exact = "the sides grow from 40 to 75, and the round top shrinks to fit between them"
holds = [
  "A = [-30, 0]",
  "B = [30, 0]",
  "x(O) = 0",
  "angle([-0.28, 0.96], T - B) = 0",
  "angle([0.28, 0.96], S - A) = 0",
  "dot(T - O, [-0.28, 0.96]) = 0",
  "dot(S - O, [0.28, 0.96]) = 0",
  "dist(O, S) = dist(O, T)",
  "sqrt((30 + x(T))*y(T) + dist(O, T)**2*(angle(T - O, S - O) - sin(angle(T - O, S - O)))/2) = sqrt(area)",
]

[let]
side = "40 + 35*s"
r = "(30 - 0.28*side)/0.96"
top = "[30 - 0.28*side, 0.96*side]"
sweep = "pi - 2*atan2(7, 24)"
area = "(30 + x(top))*y(top) + r**2*(sweep - sin(sweep))/2"

[answer]
A = [-30, 0]
B = [30, 0]
T = "top"
S = "[-x(T), y(T)]"
O = "T - r*[0.96, 0.28]"

[draw]
lines = [["A", "B"], ["B", "T"], ["A", "S"], ["O", "T"], ["O", "S"]]
circles = [["O", "T"]]
+++

A closed profile has a flat base from $A = (-30, 0)$ to $B = (30, 0)$, two straight sides that lean inward, and a
round top. The right side runs from $B$ to $T$ in the direction $(-0.28, 0.96)$, and the left from $A$ to $S$ in the
direction $(0.28, 0.96)$. The top is an arc about $O$, anticlockwise from $T$ to $S$ over the top, and it touches both sides
where it meets them.

One thing is left to settle it: the area inside the profile, which is given. The profile starts with sides of 40, and
the area is changed, in one step, to the larger one it is sent. The profile grows taller, and its top narrower.
