+++
title = "The line that touches a parabola and a hyperbola"
task = "solve"
tags = ["parabola", "hyperbola", "tangent"]
size = 60
exact = "the line y = 1.25 x - 15.625"
holds = [
  "dist(P, [0, 10]) = y(P) + 10",
  "dist(Q, [10, 37.875]) - dist(Q, [50, 37.875]) = 32",
  "angle(Q - P, [20, x(P)]) = 0",
  "angle(Q - P, [(y(Q) - 37.875)/144, (x(Q) - 30)/256]) = 0",
]

[shapes.parabola]
degree = 2
poles = [[-20, 10], [20, -30], [60, 90]]

[shapes.hyperbola]
degree = 2
poles = [[71.6, 9.075], [36.15384615384615, 37.875], [71.6, 66.675]]
weights = [1, 2.6, 1]

[start]
P = [18, 9]
Q = [48, 42]

[answer]
P = [25, 15.625]
Q = [50, 46.875]

[draw]
lines = [["P", "Q"]]
+++

Two conics are held. The parabola $y = x^2/40$ has its focus at $(0, 10)$ and the line $y = -10$ for its directrix. The
hyperbola has its foci at $(10, 37.875)$ and $(50, 37.875)$; of its two branches only the right one is meant, where a point is
32 nearer to the second focus than to the first. Its equation is $(x - 30)^2/16^2 - (y - 37.875)^2/12^2 = 1$.

One straight line touches both, the parabola at $P$ and the hyperbola at $Q$. Find the two points. Of the lines that
touch both, two rise to the right and touch the hyperbola on its upper half. It is the less steep of those.
