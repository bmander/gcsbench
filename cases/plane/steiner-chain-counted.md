+++
title = "What the six circles leave free"
task = "diagnose"
tags = ["circle", "tangent", "over-constrained", "theorem"]
size = 72
exact = "Steiner's porism: 18 tangencies of rank 17 on 18 numbers"

[repeat]
i = 6

[diagnosis]
freedoms = 1
redundant = true
conflict = false

[start]
O = [0, 0]
Q = [14, 0]
"r{i+1}" = "120/(13 - 7*cos(pi/2 + {i}*pi/3))"
"C{i+1}" = ["(10 + 120/(13 - 7*cos(pi/2 + {i}*pi/3)))*cos(2*atan2(4*sin(pi/4 + {i}*pi/6), 3*cos(pi/4 + {i}*pi/6)))", "(10 + 120/(13 - 7*cos(pi/2 + {i}*pi/3)))*sin(2*atan2(4*sin(pi/4 + {i}*pi/6), 3*cos(pi/4 + {i}*pi/6)))"]

[draw]
circles = [["O", 10], ["Q", 36], ["C{i+1}", "r{i+1}"]]
+++

The ring of six circles of "Six circles rolling between two", with nothing driven. A circle of radius 10 about
$O = (0, 0)$ and one of radius 36 about $Q = (14, 0)$ are held. Six circles between them, with centers
$C_1 \ldots C_6$ and radii $r_1 \ldots r_6$ free, each touch the inner circle from outside, the outer from
inside, and the next in the ring, the sixth touching the first.

The start is a true position of the ring. There are 18 tangencies for 18 numbers, and by Steiner's
porism one of them follows from the rest: the ring has one freedom, it says more than it needs to, and
nothing in it conflicts.
