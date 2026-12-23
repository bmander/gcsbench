+++
title = "Sixteen bars that ought not to move"
task = "move"
tags = ["distance", "mechanism", "over-constrained", "paradox"]
sends = ["w"]
size = 100
frames = 40
exact = "the two fours stay rectangles about one center, and the products of their half sides stay as they are"
tex = "x\\,u = 600,\\quad y\\,v = 720,\\quad x^2 + u^2 + y^2 + v^2 = 3521"
holds = [
  "A0 = [0, 0]",
  "y(A1) = 0",
  "x(A1) = w",
  "dist(A0, B0)**2/100 = 8.81",
  "dist(A1, B1)**2/100 = 8.81",
  "dist(A2, B2)**2/100 = 8.81",
  "dist(A3, B3)**2/100 = 8.81",
  "dist(A0, B1)**2/100 = 32.81",
  "dist(A1, B0)**2/100 = 32.81",
  "dist(A2, B3)**2/100 = 32.81",
  "dist(A3, B2)**2/100 = 32.81",
  "dist(A0, B3)**2/100 = 37.61",
  "dist(A3, B0)**2/100 = 37.61",
  "dist(A1, B2)**2/100 = 37.61",
  "dist(A2, B1)**2/100 = 37.61",
  "dist(A0, B2)**2/100 = 61.61",
  "dist(A2, B0)**2/100 = 61.61",
  "dist(A1, B3)**2/100 = 61.61",
  "dist(A3, B1)**2/100 = 61.61",
]

[let]
w = "80 - 40*s"
a = "w/2"
u = "600/a"
rest = "3521 - a**2 - u**2"
b = "sqrt((rest - sqrt(rest**2 - 4*720**2))/2)"
v = "720/b"

[answer]
A0 = [0, 0]
A1 = "[2*a, 0]"
A2 = "[2*a, 2*b]"
A3 = "[0, 2*b]"
B0 = "[a - u, b - v]"
B1 = "[a + u, b - v]"
B2 = "[a + u, b + v]"
B3 = "[a - u, b + v]"

[draw]
lines = [["A0", "B0"], ["A0", "B1"], ["A0", "B2"], ["A0", "B3"], ["A1", "B0"], ["A1", "B1"], ["A1", "B2"], ["A1", "B3"], ["A2", "B0"], ["A2", "B1"], ["A2", "B2"], ["A2", "B3"], ["A3", "B0"], ["A3", "B1"], ["A3", "B2"], ["A3", "B3"]]
trace = ["A2", "B0", "B2"]
+++

Eight pins in a plane, $A_0$ to $A_3$ and $B_0$ to $B_3$, and sixteen rigid bars: every $A$ is joined to every $B$. The bars pass
over one another freely. Their lengths are the square roots of these numbers:

| | $B_0$ | $B_1$ | $B_2$ | $B_3$ |
|---|---|---|---|---|
| $A_0$ | 881 | 3281 | 6161 | 3761 |
| $A_1$ | 3281 | 881 | 3761 | 6161 |
| $A_2$ | 6161 | 3761 | 881 | 3281 |
| $A_3$ | 3761 | 6161 | 3281 | 881 |

$A_0$ is held at the origin and $A_1$ is kept on the x axis, to the right of it. Each frame gives the distance $w$ between them, for
which there is no bar. It runs from 80 down to 40. Find where all the pins stand.

Eight pins have thirteen ways to change their shape, and thirteen bars in general hold them. Here are sixteen, and
the frame moves all the same, as A. C. Dixon found in 1899: three of the bars say nothing new, at every step of the
way. A solver that takes them for a conflict has to refuse a motion that is there.
