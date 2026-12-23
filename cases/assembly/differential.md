+++
title = "A car's differential, taking a bend"
task = "move"
tags = ["gear", "bevel gear", "revolute", "coupled"]
sends = ["g", "r"]
size = 100
frames = 48
exact = "the crown turns at 11/41 of the engine, and the two wheels' angles average to the crown's"
tex = "\\ell = \\tfrac{22}{41}g - r"
holds = [
  "at(shaft, 0, 0, 0) = [0, 0, 0]",
  "along(shaft, 0, 1, 0) = [0, 1, 0]",
  "along(shaft, 1, 0, 0) = [cos(g), 0, -sin(g)]",
  "at(crown, 0, 0, 0) = [0, 0, 0]",
  "along(crown, 1, 0, 0) = [1, 0, 0]",
  "at(left, 0, 0, 0) = [0, 0, 0]",
  "along(left, 1, 0, 0) = [1, 0, 0]",
  "at(right, 0, 0, 0) = [0, 0, 0]",
  "along(right, 1, 0, 0) = [1, 0, 0]",
  "along(right, 0, 1, 0) = [0, cos(r), sin(r)]",
  "at(spider, 0, 0, 0) = [0, 0, 0]",
  "along(spider, 0, 0, 1) = along(crown, 0, 0, 1)",
  "phase(11*atan2(-z(along(shaft, 1, 0, 0)), x(along(shaft, 1, 0, 0))) - 41*atan2(z(along(crown, 0, 1, 0)), y(along(crown, 0, 1, 0)))) = 0",
  "phase(16*atan2(z(along(left, 0, 1, 0)), y(along(left, 0, 1, 0))) - 16*atan2(z(along(crown, 0, 1, 0)), y(along(crown, 0, 1, 0))) - 10*atan2(dot(along(spider, 1, 0, 0), along(crown, 0, 1, 0)), dot(along(spider, 1, 0, 0), along(crown, 1, 0, 0)))) = 0",
  "phase(16*atan2(z(along(right, 0, 1, 0)), y(along(right, 0, 1, 0))) - 16*atan2(z(along(crown, 0, 1, 0)), y(along(crown, 0, 1, 0))) + 10*atan2(dot(along(spider, 1, 0, 0), along(crown, 0, 1, 0)), dot(along(spider, 1, 0, 0), along(crown, 1, 0, 0)))) = 0",
]

[let]
g = "8*pi*s"
c = "g*11/41"
r = "c + 1.1*sin(pi*s)**2"
l = "2*c - r"
p = "(l - c)*1.6"

[answer]
shaft = "frame([0, 0, 0], [cos(g), 0, -sin(g)], [0, 1, 0])"
crown = "frame([0, 0, 0], [1, 0, 0], [0, cos(c), sin(c)])"
left = "frame([0, 0, 0], [1, 0, 0], [0, cos(l), sin(l)])"
right = "frame([0, 0, 0], [1, 0, 0], [0, cos(r), sin(r)])"
spider = "frame([0, 0, 0], [cos(p), sin(p)*cos(c), sin(p)*sin(c)], [-sin(p), cos(p)*cos(c), cos(p)*sin(c)])"

[parts]
shaft = [{ cylinder = [0, -80, 0, 0, -46, 0, 4] }, { cylinder = [0, -46, 0, 0, -38, 0, 11] }, { box = [6, -48, -1.5, 11, -46, 1.5] }]
crown = [{ cylinder = [13, 0, 0, 19, 0, 0, 41] }, { box = [-4, -4, 18, 19, 4, 23] }, { box = [10, 25, -2, 13, 39, 2] }]
left = [{ cylinder = [-16, 0, 0, -9, 0, 0, 16] }, { cylinder = [-60, 0, 0, -16, 0, 0, 4] }, { box = [-60, 3, -1.5, -54, 12, 1.5] }]
right = [{ cylinder = [9, 0, 0, 12, 0, 0, 16] }, { cylinder = [12, 0, 0, 60, 0, 0, 4] }, { box = [54, 3, -1.5, 60, 12, 1.5] }]
spider = [{ cylinder = [0, 0, 9, 0, 0, 16, 9] }, { box = [4, -1.5, 16, 9, 1.5, 17.5] }]
+++

The differential of a car's back axle, in five rigid parts. Every part's own origin is at the world's, $O = (0, 0, 0)$, and stays there, and all their axes
start along the world's. All the gears are bevel gears, whose cones have their apexes at $O$.

- The **shaft** comes from the engine along the y axis, from the side of negative y, and turns about it. It carries a bevel gear with 11 teeth.
- The **crown** turns about the x axis. It is a bevel gear with 41 teeth, in mesh with the shaft's, which it meets on the side of positive x. It carries a pin along its own z axis.
- The **spider** is a bevel gear with 10 teeth that turns on that pin, about the crown's own z axis.
- The **left** and **right** half axles turn about the x axis, one on either side of $O$: left is on the side of negative x. Each has a bevel gear with 16 teeth, and
  both of these are in mesh with the spider, from its two sides.

Gears in mesh roll on one another without slipping. So where the shaft turns by $g$ about the y axis, the crown turns by $\frac{11}{41}g$ about the x axis, both right-handed.
Seen from the crown, the half axles turn opposite ways by the same angle.

The car takes a bend. Each frame gives two angles: $g$, that the shaft has turned through, from 0 to $8\pi$, and $r$, that the right half axle has turned through about the x axis.
Find where all five parts stand. Gears that slip by whole teeth between two frames are somewhere else.
