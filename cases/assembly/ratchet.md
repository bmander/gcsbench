+++
title = "A ratchet, worked to and fro"
task = "move"
tags = ["contact", "intermittent", "one-way", "history"]
sends = ["a"]
size = 90
frames = 72
exact = "20° idle, then 30° together with the lever, on every stroke but the first"
holds = [
  "at(lever, 0, 0, 0) = [0, 0, 0]",
  "along(lever, 0, 0, 1) = [0, 0, 1]",
  "along(lever, 1, 0, 0) = [cos(a), sin(a), 0]",
  "at(wheel, 0, 0, 0) = [0, 0, 0]",
  "along(wheel, 0, 0, 1) = [0, 0, 1]",
]

[let]
a = "rad(25 - 25*cos(6*pi*s))"
# which stroke it is, from 0, and how far through it
stroke = "min(2, 3*s - (3*s)%1)"
part = "3*s - stroke"
stood = "pick(stroke - 1, 20 + 30*stroke, 0)"
w = "rad(pick(part - 0.5, 50 + 30*stroke, max(stood, deg(a) + 30*stroke)))"

[answer]
lever = "frame([0, 0, 0], [cos(a), sin(a), 0], [-sin(a), cos(a), 0])"
wheel = "frame([0, 0, 0], [cos(w), sin(w), 0], [-sin(w), cos(w), 0])"

[parts]
wheel = [{ cylinder = [0, 0, -4, 0, 0, 0, 32] }, { sheet = [27.7128, -16.0, 39.9939, -0.6981, 40.0, 0.0, 32.0, 0.0] }, { sheet = [32.0, 0.0, 34.9848, 19.3924, 34.641, 20.0, 27.7128, 16.0] }, { sheet = [27.7128, 16.0, 20.6015, 34.2867, 20.0, 34.641, 16.0, 27.7128] }, { sheet = [16.0, 27.7128, 0.6981, 39.9939, 0.0, 40.0, 0.0, 32.0] }, { sheet = [0.0, 32.0, -19.3924, 34.9848, -20.0, 34.641, -16.0, 27.7128] }, { sheet = [-16.0, 27.7128, -34.2867, 20.6015, -34.641, 20.0, -27.7128, 16.0] }, { sheet = [-27.7128, 16.0, -39.9939, 0.6981, -40.0, 0.0, -32.0, 0.0] }, { sheet = [-32.0, 0.0, -34.9848, -19.3924, -34.641, -20.0, -27.7128, -16.0] }, { sheet = [-27.7128, -16.0, -20.6015, -34.2867, -20.0, -34.641, -16.0, -27.7128] }, { sheet = [-16.0, -27.7128, -0.6981, -39.9939, 0.0, -40.0, 0.0, -32.0] }, { sheet = [0.0, -32.0, 19.3924, -34.9848, 20.0, -34.641, 16.0, -27.7128] }, { sheet = [16.0, -27.7128, 34.2867, -20.6015, 34.641, -20.0, 27.7128, -16.0] }]
lever = [{ box = [-8, -5, 4, 90, 5, 8] }, { cylinder = [44, 0, 0, 44, 0, 4, 4] }, { sheet = [40.4938, -0.7068, 43.8928, -3.0693, 43.9933, 0.7679, 33.0, 0.0] }]
+++

A wheel and a lever turn about the z axis, each about its own. Their own origins stay at the world's, and at the start their own axes are along the world's.

- The **wheel** has twelve teeth, 30° apart, and one of them has its steep face along the wheel's own x axis. All the steep faces look the same way: clockwise, seen from above.
- The **lever** carries a pawl, held against the teeth by a spring, whose tip is on the lever's own x axis. When the lever turns anticlockwise, the tip comes
  up against the first steep face ahead of it, and from there on pushes the wheel round with it. When it turns back, the pawl slides over the backs of the teeth, and drops
  behind each one whose steep face it passes.

The wheel has a brake: it turns only when it is pushed, and stands where it is left. At the start the tip is already up against a tooth.

Each frame gives the angle $a$ that the lever stands at. It is worked from 0 to 50° and back, three times. Find where the lever and the wheel stand.

The first stroke turns the wheel by 50°. On the way back the pawl drops behind one more tooth, and so every later stroke goes 20° before it takes hold.
Where the wheel stands is not settled by the lever: it is what the strokes so far have left it at.
