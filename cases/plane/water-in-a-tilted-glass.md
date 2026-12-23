+++
title = "Water in a glass that is tilted until its bottom shows"
task = "move"
tags = ["area", "changing shape", "point on line"]
sends = ["t"]
size = 110
frames = 48
exact = "a trapezoid of water while the bottom is covered, and a triangle once it is not"
tex = "h = 30 + 20\\tan t \\ \\text{ to } \\tan t = \\tfrac32, \\ \\text{ then } h = \\sqrt{2400\\tan t}"
holds = [
  "A = 40*[-cos(t), sin(t)]",
  "C = 110*[sin(t), cos(t)]",
  "D = A + C",
  "off(R, [0, 0], C) = 0",
  "y(L) = y(R)",
  "pick(y(L) - y(A), off(L, A, D), off(L, A, [0, 0])) = 0",
  "(cross(R, L) + pick(y(L) - y(A), cross(L, A), 0))/80 = 30",
]

[let]
t = "rad(75)*sin(pi*s)"
up = "[sin(t), cos(t)]"
steep = "20*tan(t) - 30"

[answer]
A = "40*[-cos(t), sin(t)]"
C = "110*up"
D = "A + C"
R = "pick(steep, sqrt(2400*max(tan(t), 1)), 30 + 20*tan(t))*up"
L = "pick(steep, sqrt(2400/max(tan(t), 1))*[-cos(t), sin(t)], A + (30 - 20*tan(t))*up)"

[draw]
lines = [[[0, 0], "A"], [[0, 0], "C"], ["A", "D"], ["L", "R"]]
+++

A glass is drawn from the side, as a flat figure: a bottom 40 wide and two walls 110 high, square to it. It stands on the corner
$O = (0, 0)$, about which it is tilted. The bottom runs from $O$ to $A$, one wall from $O$ up to $C$, and the other from $A$ up to $D$.
Upright, $A = (-40, 0)$, $C = (0, 110)$ and $D = (-40, 110)$.

There is water in it, 30 deep when the glass is upright, so that the water's section has the area 1200. It never spills, and its
surface is always level.

The glass is tilted clockwise about $O$ through the angle $t$, which each frame gives: from 0 to 75° and back. The surface of the water
meets the wall $OC$ at $R$. Its other end, $L$, is on the wall $AD$ while the bottom is all under water. Past a certain tilt the water no longer
reaches that wall, and $L$ is on the bottom, between $O$ and $A$.

Find $A$, $C$, $D$, $L$ and $R$.
