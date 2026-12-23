+++
title = "A planetary gear, its sun turned twice round"
task = "move"
tags = ["gear", "revolute"]
sends = ["t"]
size = 60
frames = 48
exact = "the carrier turns at 20/72 of the sun, and each planet at -2.25 times the carrier"
holds = [
  "along(sun, 1, 0, 0) = [cos(t), sin(t), 0]",
  "along(sun, 0, 0, 1) = [0, 0, 1]",
  "along(carrier, 0, 0, 1) = [0, 0, 1]",
  "along(p{i+1}, 0, 0, 1) = [0, 0, 1]",
  "at(sun, 0, 0, 0) = [0, 0, 0]",
  "at(carrier, 0, 0, 0) = [0, 0, 0]",
  "at(p{i+1}, 0, 0, 0) = at(carrier, 36*cos(2*pi*{i}/3), 36*sin(2*pi*{i}/3), 0)",
  "phase(20*spin(sun) + 16*spin(p{i+1}) - 36*spin(carrier)) = 0",
  "phase(36*spin(carrier) + 16*spin(p{i+1})) = 0",
]

[repeat]
i = 3

[let]
t = "4*pi*s"
c = "t*20/72"

[answer]
sun = "frame([0, 0, 0], [cos(t), sin(t), 0], [-sin(t), cos(t), 0])"
carrier = "frame([0, 0, 0], [cos(c), sin(c), 0], [-sin(c), cos(c), 0])"
"p{i+1}" = "frame(at(carrier, 36*cos(2*pi*{i}/3), 36*sin(2*pi*{i}/3), 0), [cos(-2.25*c), sin(-2.25*c), 0], [-sin(-2.25*c), cos(-2.25*c), 0])"

[parts]
sun = [{ cylinder = [0, 0, 0, 0, 0, 6, 20] }, { box = [12, -1.5, 6, 20, 1.5, 7.5] }]
p1 = [{ cylinder = [0, 0, 0, 0, 0, 6, 16] }, { box = [8, -1.5, 6, 16, 1.5, 7.5] }]
p2 = [{ cylinder = [0, 0, 0, 0, 0, 6, 16] }, { box = [8, -1.5, 6, 16, 1.5, 7.5] }]
p3 = [{ cylinder = [0, 0, 0, 0, 0, 6, 16] }, { box = [8, -1.5, 6, 16, 1.5, 7.5] }]
carrier = [{ cylinder = [0, 0, -5, 0, 0, -2, 14] }, { cylinder = [36, 0, -5, 36, 0, -2, 6] }, { cylinder = [-18, 31.176915, -5, -18, 31.176915, -2, 6] }, { cylinder = [-18, -31.176915, -5, -18, -31.176915, -2, 6] }]

[draw]
still = [{ ring = [0, 0, 3, 0, 0, 4, 54, 2] }]
+++

A planetary gear in five rigid parts, all turning about axes parallel to z. Its **ring**, with 52 teeth on the inside, does not move.

- The **sun** has 20 teeth and turns about the z axis. Its own origin is at the world's.
- The **carrier** turns about the z axis too, and its own origin is at the world's. It has three pins, at 36 from the axis, in the
  directions 0°, 120° and 240° of its own frame.
- Each of the three **planets**, `p1`, `p2` and `p3`, has 16 teeth and turns on one of the carrier's pins, in that order. Its own
  origin is on the pin.

Every planet is in mesh with the sun, on its outside, and with the ring. The radius of a pitch circle is the number of teeth: 20, 16
and 52. Meshed gears roll on one another without slipping.

At the start all five parts have their axes along the world's. The sun is then driven through the angle $t$, twice round,
anticlockwise. Find where the carrier and the planets are. Gears that slip by whole teeth between two frames are somewhere else.
