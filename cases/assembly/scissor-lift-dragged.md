+++
title = "A scissor lift, pulled up from almost flat"
task = "drag"
drag = ["platform", 10, 0, 1]
tags = ["linkage", "revolute", "slider", "over-constrained", "large", "near-singular"]
sends = ["px", "py", "pz"]
size = 80
frames = 40
exact = "every bar at the angle a, 80 sin a the height"
holds = [
  "at(up1, -10, 0, 0) = [0, 0, 0]",
  "[y(at(down1, 10, 0, 0)), z(at(down1, 10, 0, 0))] = [0, 0]",
  "along(up{i+1}, 0, 1, 0) = [0, 1, 0]",
  "along(down{i+1}, 0, 1, 0) = [0, 1, 0]",
  "at(up{i+1}, 0, 0, 0) = at(down{i+1}, 0, 0, 0)",
  "at(up2, -10, 0, 0) = at(down1, -10, 0, 0)",
  "at(down2, 10, 0, 0) = at(up1, 10, 0, 0)",
  "at(up3, -10, 0, 0) = at(down2, -10, 0, 0)",
  "at(down3, 10, 0, 0) = at(up2, 10, 0, 0)",
  "at(up4, -10, 0, 0) = at(down3, -10, 0, 0)",
  "at(down4, 10, 0, 0) = at(up3, 10, 0, 0)",
  "at(platform, 0, 0, 0) = at(down4, -10, 0, 0)",
  "along(platform, 0, 1, 0) = [0, 1, 0]",
  "off(at(up4, 10, 0, 0), at(platform, 0, 0, 0), at(platform, 1, 0, 0)) = 0",
]

[repeat]
i = 4

[let]
px = "10"
py = "0"
pz = "39 - 30*cos(2*pi*s)"
a = "asin((pz - 1)/80)"
hinge = "[0, 1, 0]"

[answer]
"up{i+1}" = "frame([10*cos(a), 0, (20*{i} + 10)*sin(a)], [cos(a), 0, sin(a)], hinge)"
"down{i+1}" = "frame([10*cos(a), 0, (20*{i} + 10)*sin(a)], [cos(a), 0, -sin(a)], hinge)"
platform = "frame([0, 0, pz - 1], [1, 0, 0], hinge)"

[parts]
"up{i+1}" = [{ box = [-10.6, -0.9, -0.5, 10.6, -0.1, 0.5] }]
"down{i+1}" = [{ box = [-10.6, 0.1, -0.5, 10.6, 0.9, 0.5] }]
platform = [{ box = [-1, -4, 0.5, 21, 4, 1] }]

[draw]
floor = [[-3, -6, -0.6, 26, 0, 0, 0, 12, 0]]
trace = [["platform", 10, 0, 1]]
+++

A lift of four pairs of crossed bars, one above the other, with a platform on top: nine rigid parts, all of whose
hinges are about the y direction.

- Each bar is 20 long, along its own x axis, with its own origin at its middle and its ends at
  $(\pm10, 0, 0)$. In each pair the bar **up** rises to the right and **down** falls to the right, and the two
  are hinged together at their middles. The pairs are numbered from the ground: $up_1$ and $down_1$, to $up_4$ and
  $down_4$.
- The left end of $up_1$, its $(-10, 0, 0)$, is hinged to the ground at the origin. The right end of $down_1$, its
  $(10, 0, 0)$, slides on the x axis.
- The left end of each higher $up$ is hinged to the left end of the $down$ below it, and the right end of each
  higher $down$ to the right end of the $up$ below it.
- The **platform** is hinged by its own origin to the left end of $down_4$. The right end of $up_4$ slides along
  the platform's own x axis.

Every part's own y axis is along the world's, and all the points named stay in the plane $y = 0$.

A pointer pulls the point $(10, 0, 1)$ of the platform straight up from $(10, 0, 9)$ to $(10, 0, 69)$ and down again.
Each frame gives the pointer's place, $(p_x, p_y, p_z)$.

The lift has one freedom, and it starts nearly flat: the bars lie less than 6° from level, and a pair that
closed and opened the other way would keep every length. The answer is the lift that rises as one, its
platform level and above it, pointing right.
