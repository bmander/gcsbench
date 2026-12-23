+++
title = "Water in a closed box, tilted two ways"
task = "move"
tags = ["volume", "changing shape", "solid"]
sends = ["a", "b", "v"]
size = 80
frames = 48
exact = "a box cut by a plane: a corner's worth, less those for the edges that are all under water, plus those for the faces"
tex = "v = \\frac{120000}{6pqr}\\Bigl(h^3 - \\sum (h - p)_+^3 + \\sum (h - p - q)_+^3\\Bigr)"
holds = [
  "at(box, 0, 0, 0) = [0, 0, 0]",
  "along(box, 1, 0, 0) = [cos(b), 0, sin(b)]",
  "along(box, 0, 1, 0) = [-sin(a)*sin(b), cos(a), sin(a)*cos(b)]",
  "20000/(p*q*r)*(h**3 - max(0, h - p)**3 - max(0, h - q)**3 - max(0, h - r)**3 + max(0, h - p - q)**3 + max(0, h - q - r)**3 + max(0, h - r - p)**3)/2400 = v/2400",
]

[let]
a = "rad(15 + 25*s)"
b = "rad(10 + 25*s)"
# how high each edge from the lowest corner reaches, and the surface, on its way from near the bottom to near the top
p = "60*sin(b)"
q = "40*sin(a)*cos(b)"
r = "50*cos(a)*cos(b)"
level = "(p + q + r)*(0.12 + 0.76*s)"
v = "20000/(p*q*r)*(level**3 - max(0, level - p)**3 - max(0, level - q)**3 - max(0, level - r)**3 + max(0, level - p - q)**3 + max(0, level - q - r)**3 + max(0, level - r - p)**3)"

[answer]
box = "frame([0, 0, 0], [cos(b), 0, sin(b)], [-sin(a)*sin(b), cos(a), sin(a)*cos(b)])"
h = "level"

[parts]
# the box's edges
box = [
  { box = [0, -0.6, -0.6, 60, 0, 0] }, { box = [0, -0.6, 50, 60, 0, 50.6] }, { box = [0, 40, -0.6, 60, 40.6, 0] }, { box = [0, 40, 50, 60, 40.6, 50.6] },
  { box = [-0.6, 0, -0.6, 0, 40, 0] }, { box = [-0.6, 0, 50, 0, 40, 50.6] }, { box = [60, 0, -0.6, 60.6, 40, 0] }, { box = [60, 0, 50, 60.6, 40, 50.6] },
  { box = [-0.6, -0.6, 0, 0, 0, 50] }, { box = [-0.6, 40, 0, 0, 40.6, 50] }, { box = [60, -0.6, 0, 60.6, 0, 50] }, { box = [60, 40, 0, 60.6, 40.6, 50] },
]

[draw]
water = ["box", 60, 40, 50, "h"]
floor = [[-45, -40, 0, 120, 0, 0, 0, 100, 0]]
+++

A closed box measures 60 by 40 by 50 inside. One corner of its inside, its own origin, stands on the floor at the world's origin, and its three edges from there run along its own x,
y and z axes, 60, 40 and 50 long.

It is tilted about that corner: first through the angle $a$ about the world's x axis, then so that its own x axis rises by the angle $b$ over the world's, about the world's y axis. So
its own x axis runs along $(\cos b, 0, \sin b)$ and its own y axis along $(-\sin a \sin b, \cos a, \sin a \cos b)$.

There is water in it, of the volume $v$, whose surface is level. The box is tilted further as water runs in: each frame gives $a$, $b$ and $v$. $a$ goes from 15° to 40° and $b$ from
10° to 35°. Find where the box stands, and how high the surface is over the floor, $h$.

The surface is a flat figure whose sides are where it meets the walls. It has three sides, four, five or six, according to which corners of the box are under water, and
that changes as the box fills.
