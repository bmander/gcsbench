+++
title = "A door on two hinges"
task = "diagnose"
tags = ["revolute", "over-constrained"]
size = 25
exact = "ten statements of rank 5 on one part"

[diagnosis]
freedoms = 1
redundant = true
conflict = false

[start]
door = "frame([0, 0, 0], [cos(pi/6), sin(pi/6), 0], [-sin(pi/6), cos(pi/6), 0])"

[parts]
door = [{ box = [0.5, -0.4, 0, 10, 0.4, 20] }, { cylinder = [0, 0, 2, 0, 0, 5, 0.6] }, { cylinder = [0, 0, 15, 0, 0, 18, 0.6] }]

[draw]
floor = [[-4, -4, 0, 16, 0, 0, 0, 14, 0]]
+++

A **door** hangs on two hinges. Each is a whole hinge: it holds one point of the door to one of the ground, and
the door's own z axis along the world's.

- The lower holds the door's $(0, 0, 3)$ at the world's $(0, 0, 3)$.
- The upper holds the door's $(0, 0, 17)$ at the world's $(0, 0, 17)$.

The start has the door open by 30°. The two hinges say the same five things in two places. The door has one
freedom, it is held more than it needs to be, and nothing conflicts.
