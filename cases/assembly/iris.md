+++
title = "The iris of a camera, closed and opened"
task = "move"
tags = ["pattern", "revolute", "slot"]
sends = ["t"]
size = 100
frames = 40
exact = "a pin where a circle of radius 30 about its pivot crosses a slot turned by t"
holds = [
  "at(drive, 0, 0, 0) = [0, 0, 0]",
  "along(drive, 1, 0, 0) = [cos(t), sin(t), 0]",
  "along(drive, 0, 0, 1) = [0, 0, 1]",
  "at(b1, 0, 0, 0) = [50, 0, 0]",
  "along(b1, 0, 0, 1) = [0, 0, 1]",
  "y(into(drive, at(b1, 30, 0, 0))) = 0",
  "at(b{i+2}, 0, 0, 0) = turn(at(b{i+1}, 0, 0, 0), [0, 0, 1], pi/3)",
  "along(b{i+2}, 1, 0, 0) = turn(along(b{i+1}, 1, 0, 0), [0, 0, 1], pi/3)",
  "along(b{i+2}, 0, 0, 1) = [0, 0, 1]",
]

[repeat]
i = 5
j = 6

[let]
t = "rad(30)*sin(2*pi*s)"
r = "50*cos(t) - sqrt(900 - 2500*sin(t)*sin(t))"
ex = "(r*cos(t) - 50)/30"
ey = "r*sin(t)/30"

[answer]
drive = "frame([0, 0, 0], [cos(t), sin(t), 0], [-sin(t), cos(t), 0])"
"b{j+1}" = "frame(turn([50, 0, 0], [0, 0, 1], {j}*pi/3), turn([ex, ey, 0], [0, 0, 1], {j}*pi/3), turn([-ey, ex, 0], [0, 0, 1], {j}*pi/3))"

[parts]
drive = [{ box = [14, -2, -3, 42, 2, -2] }, { box = [-42, -2, -3, -14, 2, -2] }]
b1 = [{ box = [-4, -9, 0, 38, 5, 1] }, { cylinder = [30, 0, -4, 30, 0, 2, 1.5] }]
b2 = [{ box = [-4, -9, 0, 38, 5, 1] }, { cylinder = [30, 0, -4, 30, 0, 2, 1.5] }]
b3 = [{ box = [-4, -9, 0, 38, 5, 1] }, { cylinder = [30, 0, -4, 30, 0, 2, 1.5] }]
b4 = [{ box = [-4, -9, 0, 38, 5, 1] }, { cylinder = [30, 0, -4, 30, 0, 2, 1.5] }]
b5 = [{ box = [-4, -9, 0, 38, 5, 1] }, { cylinder = [30, 0, -4, 30, 0, 2, 1.5] }]
b6 = [{ box = [-4, -9, 0, 38, 5, 1] }, { cylinder = [30, 0, -4, 30, 0, 2, 1.5] }]

[draw]
still = [{ ring = [0, 0, -4, 0, 0, -3, 54, 3] }]
+++

The iris of a camera has six equal blades, `b1` to `b6`, between a fixed plate and a ring. All of them turn about axes parallel to z.

- The ring, `drive`, turns about the z axis, and its own origin is at the world's. It has six radial slots, straight out from its center, at
  0°, 60°, … 300° from its own x axis.
- The blade `b1` turns on a pivot of the plate at $(50, 0, 0)$, where its own origin is. It has a pin at $(30, 0, 0)$ of its own frame, and
  the pin is in the ring's first slot.
- The six blades are a circular pattern: each is the one before it, turned by 60° about the z axis.

At the start the ring's axes are along the world's, and `b1` points straight in, its x axis along $-x$, so that its pin is 20 from the
center. The ring is then driven through the angle $t$: to 30°, back past 0 to -30°, and back. The pins stay on the near side of the
slots. Find where the blades are.
