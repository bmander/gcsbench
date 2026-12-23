+++
title = "Three struts, as long as they can be"
task = "solve"
tags = ["distance", "tensegrity", "singular", "second order"]
size = 80
exact = "the upper triangle turned by 150 degrees, where a strut's length is greatest"
tex = "L^2 = 50^2 + 2\\sqrt3\\,30^2"
holds = [
  "A0 = [30, 0, 0]",
  "A1 = [-15, 15*sqrt(3), 0]",
  "A2 = [-15, -15*sqrt(3), 0]",
  "dist(B{i}, B{(i+1)%3}) = 30*sqrt(3)",
  "dist(A{i}, B{(i+2)%3}) = 50",
  "dist(A{i}, B{i}) = sqrt(2500 + 1800*sqrt(3))",
]

[repeat]
i = 3

[let]
high = "sqrt(2500 - 1800*(1 - cos(pi/6)))"

[start]
A0 = [30, 0, 0]
A1 = "[-15, 15*sqrt(3), 0]"
A2 = "[-15, -15*sqrt(3), 0]"
"B{i}" = "[25*cos(rad(120*{i} + 120)), 25*sin(rad(120*{i} + 120)), 40]"

[answer]
A0 = [30, 0, 0]
A1 = "[-15, 15*sqrt(3), 0]"
A2 = "[-15, -15*sqrt(3), 0]"
"B{i}" = "[30*cos(rad(120*{i} + 150)), 30*sin(rad(120*{i} + 150)), high]"

[draw]
lines = [["A{i}", "B{i}"], ["A{i}", "A{(i+1)%3}"], ["B{i}", "B{(i+1)%3}"], ["A{i}", "B{(i+2)%3}"]]
+++

Three struts and nine cables make a tower that stands with no strut touching another. Its foot is a triangle held on the ground, $A_0 = (30, 0, 0)$,
$A_1 = (-15, 15\sqrt3, 0)$ and $A_2 = (-15, -15\sqrt3, 0)$. Its top is a triangle of cables, $B_0B_1B_2$, with sides of $30\sqrt3$, above the ground.

Three more cables, each 50 long, run up from the foot to the top: from $A_0$ to $B_2$, from $A_1$ to $B_0$ and from $A_2$ to $B_1$. The struts run from $A_0$ to $B_0$, from $A_1$
to $B_1$ and from $A_2$ to $B_2$, and each is $\sqrt{2500 + 1800\sqrt3}$ long. Find $B_0$, $B_1$ and $B_2$.

That length is the longest that the cables let a strut have, which is what makes the tower stiff: with struts any longer there is no
such figure, and with any shorter there are two. Where the two become one the equations are singular. Nine lengths fix nine coordinates, but there they
have only the rank of eight, and a solver that goes by the tangent gets half as far at each step as it expects.
