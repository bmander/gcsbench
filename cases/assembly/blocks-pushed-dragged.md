+++
title = "Blocks pushed along a rail, and left there"
task = "drag"
drag = ["b", 0, 0, 10]
tags = ["contact", "limit", "prismatic"]
sends = ["px", "py", "pz"]
size = 160
frames = 48
exact = "a block stands where the farthest push left it"
holds = [
  "x(at(b, 0, 0, 0)) - x(at(a, 0, 0, 0)) >= 20",
  "x(at(c, 0, 0, 0)) - x(at(b, 0, 0, 0)) >= 20",
  "at(a, 0, 0, 0) = [x(at(a, 0, 0, 0)), 0, 0]",
  "at(b, 0, 0, 0) = [x(at(b, 0, 0, 0)), 0, 0]",
  "at(c, 0, 0, 0) = [x(at(c, 0, 0, 0)), 0, 0]",
  "along(a, 1, 0, 0) = [1, 0, 0]",
  "along(a, 0, 0, 1) = [0, 0, 1]",
  "along(b, 1, 0, 0) = [1, 0, 0]",
  "along(b, 0, 0, 1) = [0, 0, 1]",
  "along(c, 1, 0, 0) = [1, 0, 0]",
  "along(c, 0, 0, 1) = [0, 0, 1]",
]

[let]
px = "max(-50, min(50, 70*sin(2*pi*s)))"
py = 0
pz = 10
right = "max(-50, min(50, 70*sin(2*pi*min(s, 0.25))))"
left = "max(-50, min(50, 70*sin(2*pi*min(s, 0.75))))"

[answer]
a = "frame([min(-40, left - 20), 0, 0], [1, 0, 0], [0, 1, 0])"
b = "frame([px, 0, 0], [1, 0, 0], [0, 1, 0])"
c = "frame([max(45, right + 20), 0, 0], [1, 0, 0], [0, 1, 0])"

[parts]
a = [{ box = [-10, -10, 0, 10, 10, 16] }]
b = [{ box = [-10, -10, 0, 10, 10, 20] }]
c = [{ box = [-10, -10, 0, 10, 10, 16] }]

[draw]
still = [{ cylinder = [-90, 0, -2, 90, 0, -2, 2] }]
+++

Three blocks, `a`, `b` and `c`, sit in that order on a rail along the x axis. Each may slide along it and do nothing else: its own
axes stay along the world's, and its own origin is in the middle of its foot, on the x axis. Each is 20 long, so the origins of two
neighbors are never less than 20 apart. They may touch, and may not overlap.

At the start `a` is at $x = -40$, `b` at 0 and `c` at 45.

The middle block is dragged by the point $(0, 0, 10)$ of it: each frame gives the pointer's place, $(p_x, p_y, p_z)$. It goes right to
$x = 50$, left to $x = -50$, and back to 0. Nothing else is driven. The rail has friction: a block that nobody
pushes stays where it is, and one that is pushed goes no farther than it is pushed. So `b` meets `c`, pushes it out to 70 and leaves
it there, and then does the same to `a` on the other side.
