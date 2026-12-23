+++
title = "Malfatti's three circles"
task = "solve"
tags = ["circle", "tangent"]
size = 100
exact = "from the incircle and the bisectors, as Malfatti gave them"
holds = [
  "A = [0, 0]",
  "B = [84, 0]",
  "C = [30, 72]",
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
I = [36, 24]
IA = "len(I)"
IB = "dist(I, [84, 0])"
IC = "dist(I, [30, 72])"
sum = "126 - 24"
p = "24*(sum + IA - IB - IC)/(2*36)"
q = "24*(sum + IB - IC - IA)/(2*48)"
w = "24*(sum + IC - IA - IB)/(2*42)"

[start]
A = [0, 0]
B = [84, 0]
C = [30, 72]
P = [36, 20]
Q = [44, 20]
R = [36, 30]
r1 = 3
r2 = 3
r3 = 3

[answer]
A = [0, 0]
B = [84, 0]
C = [30, 72]
P = "I*(p/24)"
Q = "[84, 0] + (I - [84, 0])*(q/24)"
R = "[30, 72] + (I - [30, 72])*(w/24)"
r1 = "p"
r2 = "q"
r3 = "w"

[draw]
lines = [["A", "B"], ["B", "C"], ["C", "A"]]
circles = [["P", "r1"], ["Q", "r2"], ["R", "r3"]]
+++

A triangle has its corners held at $A = (0, 0)$, $B = (84, 0)$ and $C = (30, 72)$. Three circles lie inside it:
one about $P$ in the corner at $A$, one about $Q$ in the corner at $B$ and one about $R$ in the corner at $C$. Each
touches the two sides that meet in its corner, and each touches the other two circles from outside.

Find the three centers and the radii $r_1$, $r_2$ and $r_3$. The start is three small circles crowded round the
middle of the triangle, touching nothing.

Many circles meet these tangencies: beside the triangle, or round one another. The ones asked for are the ones
that lie inside, as Gian Francesco Malfatti set the problem in 1803.
