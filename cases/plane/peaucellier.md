+++
title = "Peaucellier's linkage, which draws a straight line"
task = "move"
tags = ["linkage", "distance", "near-singular"]
sends = ["t"]
size = 70
frames = 40
exact = "OP·OQ = 50² − 20² = 2100, so Q stays on x = 2100/32"
tex = 'OP\cdot OQ = 50^2-20^2 = 2100,\quad Q_x = \tfrac{2100}{32}'
holds = [
  "O = [0, 0]",
  "M = [16, 0]",
  "P = [16 + 16*cos(t), 16*sin(t)]",
  "dist(O, E) = 50",
  "dist(O, F) = 50",
  "dist(P, E) = 20",
  "dist(P, F) = 20",
  "dist(Q, E) = 20",
  "dist(Q, F) = 20",
]

[let]
t = "rad(40)*sin(2*pi*s)"

[answer]
O = [0, 0]
M = [16, 0]
P = ["16 + 16*cos(t)", "16*sin(t)"]
Q = "P*(2100/dot(P, P))"
E = "apex(P, Q, 20, 20)"
F = "apex(Q, P, 20, 20)"

[draw]
lines = [["O", "M"], ["M", "P"], ["O", "E"], ["O", "F"], ["P", "E"], ["E", "Q"], ["Q", "F"], ["F", "P"]]
trace = ["P", "Q"]
+++

Two arms $OE$ and $OF$, each 50 long, turn about $O = (0, 0)$, and a rhombus $PEQF$ of side 20 hangs
between their ends. Its corner $P$ is carried by a crank 16 long about $M = (16, 0)$, so it moves on
a circle through $O$, and the far corner $Q$ then moves on a straight line, $x = 65.625$.

The crank stands at the angle $t$ from the x axis, in radians, anticlockwise, and swings
$t = 40°\sin 2\pi s$: up, back, down and back again as $s$ runs from 0 to 1. At each end of the swing
the rhombus is stretched nearly flat, $E$ and $F$ close together.

$E$ starts above the line $OP$ and $F$ below it. The rhombus can also fold shut, with $Q$ on $P$ or
$E$ on $F$, and every rod is then still its own length; the answer is the open rhombus throughout.

<details>
<summary>Derivation</summary>

Let $N$ be the middle of the rhombus. $O$, $P$, $N$ and $Q$ lie on one line, square to $EF$. So
$OP \cdot OQ = (ON - PN)(ON + PN) = ON^2 - PN^2 = (OE^2 - EN^2) - (PE^2 - EN^2) = 50^2 - 20^2$.
Inversion takes a circle through its center to a straight line: with $P$ at the angle $\varphi$ from
the x axis, $OP = 32\cos\varphi$, and $Q_x = OQ\cos\varphi = 2100/32$.

</details>
