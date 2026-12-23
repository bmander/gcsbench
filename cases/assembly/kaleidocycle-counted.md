+++
title = "What a kaleidocycle leaves free"
task = "diagnose"
tags = ["linkage", "revolute", "over-constrained", "theorem"]
size = 30
exact = "thirty statements of rank 29 on five moving links"

[diagnosis]
freedoms = 1
redundant = true
conflict = false

[repeat]
i = 5

[let]
f = "rad(125)"
g = "atan2(-cos(f), 2*sin(f))"
near = "20/sqrt(3)*(sin(f)*cos(g)/2 - cos(f)*sin(g))"
far = "near/2 + 5*sqrt(3)*sin(f)*cos(g)"
up = "5*sqrt(3)*cos(f)*cos(g)"
"way{i+1}" = "[cos({i}*pi/3), sin({i}*pi/3), 0]"
way6 = "[cos(5*pi/3), sin(5*pi/3), 0]"
"p{i+1}" = "way{i+1}*({1-i%2}*far + {i%2}*near) + [0, 0, {i%2}*up]"
p6 = "way6*near + [0, 0, up]"
p7 = "p1"
"d{i+1}" = "way{i+1}*({1-i%2}*cos(f) + {i%2}*cos(g)) + [0, 0, {1-i%2}*sin(f) + {i%2}*sin(g)]"
d6 = "way6*cos(g) + [0, 0, sin(g)]"
X = "(p2 - p1)/10"
Z = "d1"
Y = "cross(Z, X)"
"o{i+2}" = "[dot(p{i+2} - p1, X), dot(p{i+2} - p1, Y), dot(p{i+2} - p1, Z)]"
"z{i+2}" = "[dot(d{i+2}, X), dot(d{i+2}, Y), dot(d{i+2}, Z)]"
"x{i+2}" = "[dot(p{i+3} - p{i+2}, X), dot(p{i+3} - p{i+2}, Y), dot(p{i+3} - p{i+2}, Z)]/10"

[start]
link1 = "frame([0, 0, 0], [1, 0, 0], [0, 1, 0])"
"link{i+2}" = "frame(o{i+2}, x{i+2}, cross(z{i+2}, x{i+2}))"

[parts]
"link{i+1}" = [{ box = [0, -0.5, -0.5, 10, 0.5, 0.5] }, { cylinder = [0, 0, -4, 0, 0, 4, 0.8] }]
link6 = [{ box = [0, -0.5, -0.5, 10, 0.5, 0.5] }, { cylinder = [0, 0, -4, 0, 0, 4, 0.8] }]
+++

The ring of "A kaleidocycle, rolled almost to its dead points", with nothing driven.

Each **link** is 10 long. Its near hinge is at its own origin, about its own z axis, and its far one at
$(10, 0, 0)$, square to the first: about the direction $(0, -1, 0)$ in link$_1$, link$_3$ and link$_5$, and
$(0, 1, 0)$ in link$_2$, link$_4$ and link$_6$. The far hinge of each link is the near hinge of the next, and
link$_6$'s is link$_1$'s. link$_1$ is held, its own frame on the world's.

The start is a true position, away from the ring's dead points. Each hinge says five things, and five links have
thirty numbers: $30 - 30 = 0$. The ring nevertheless has one freedom. One statement of the thirty follows from the
others, and nothing conflicts.
