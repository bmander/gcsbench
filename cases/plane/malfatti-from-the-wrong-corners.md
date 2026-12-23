+++
title = "Malfatti's circles, each started in another's corner"
task = "solve"
tags = ["circle", "tangent", "sides", "rough start"]
size = 120
exact = "from the incircle and the bisectors, as Malfatti gave them"
holds = [
  "A = [0, 0]",
  "B = [96, 0]",
  "C = [0, 72]",
  "off(P, A, B) = r1",
  "off(P, C, A) = r1",
  "off(Q, A, B) = r2",
  "off(Q, B, C) = r2",
  "off(R, B, C) = r3",
  "off(R, C, A) = r3",
  "dist(P, Q) = r1 + r2",
  "dist(Q, R) = r2 + r3",
  "dist(R, P) = r3 + r1",
]

[let]
I = [24, 24]
IA = "len(I)"
IB = "dist(I, [96, 0])"
IC = "dist(I, [0, 72])"
p = "24*(120 + IA - IB - IC)/(2*24)"
q = "24*(120 + IB - IC - IA)/(2*72)"
w = "24*(120 + IC - IA - IB)/(2*48)"

[start]
A = [0, 0]
B = [96, 0]
C = [0, 72]
P = [70, 10]
Q = [10, 50]
R = [10, 10]
r1 = 8
r2 = 8
r3 = 8

[answer]
A = [0, 0]
B = [96, 0]
C = [0, 72]
P = "I*(p/24)"
Q = "[96, 0] + (I - [96, 0])*(q/24)"
R = "[0, 72] + (I - [0, 72])*(w/24)"
r1 = "p"
r2 = "q"
r3 = "w"

[draw]
lines = [["A", "B"], ["B", "C"], ["C", "A"]]
circles = [["P", "r1"], ["Q", "r2"], ["R", "r3"]]
+++

A triangle has its corners held at $A = (0, 0)$, $B = (96, 0)$ and $C = (0, 72)$. Three circles lie inside it. The one about $P$
touches the sides $AB$ and $CA$, the one about $Q$ touches $AB$ and $BC$, and the one about $R$ touches $BC$ and $CA$. Each touches
the other two from outside.

Find the three centers and the radii $r_1$, $r_2$ and $r_3$. All three circles are inside the triangle, and none is inside another:
that leaves one solution.

The start is wrong in every way but size. The circle that belongs in the corner at $A$ is drawn in the corner at $B$, the one for $B$ is at $C$,
and the one for $C$ is at $A$. To get where they go they have to pass one another, and a solver that knows
only that each circle *touches* its neighbors is free to stop on the wrong side of a line, or round another circle.
Even with every circle on the inner side of the two lines it touches, and outside the other two, there are eight solutions. In only one of them are
the circles inside the triangle.
