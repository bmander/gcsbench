+++
title = "A strip, half of it bent round an arc"
task = "move"
tags = ["arc", "tangent", "arc length", "equal length"]
sends = ["cx", "cy"]
size = 150
frames = 40
exact = "the arc's radius and angle, run together"
holds = [
  "x(O) = 0",
  "dist(O, B) = y(O)",
  "angle(O - B, C - B) = -pi/2",
  "dist(B, C) = y(O)*angle([0, 0] - O, B - O)",
  "C = [cx, cy]",
]

[let]
r = "40 + 15*sin(pi*s)"
a = "rad(50 + 95*s)"
cx = "r*sin(a) + r*a*cos(a)"
cy = "r - r*cos(a) + r*a*sin(a)"

[answer]
O = [0, "r"]
B = "[r*sin(a), r - r*cos(a)]"
C = "B + r*a*[cos(a), sin(a)]"

[draw]
lines = [["B", "C"], ["O", "B"], [[-40, 0], [0, 0]]]
circles = [["O", "B"]]
trace = ["C"]
+++

A strip leaves the origin along the positive x axis and is bent to the left at once: from the origin to $B$ it is an arc of a circle
about $O$, anticlockwise, and from $B$ to its end $C$ it is straight, with no kink at $B$. The bent half is as long as the
straight one: the length of the arc is equal to the distance $BC$.

Neither the length nor the radius is given. What is given, each frame, is the place of the end, $C = (c_x, c_y)$. The arc
starts at 50° with a radius of 40. As $C$ is carried round, it opens to 145° and never gets to half a turn.
