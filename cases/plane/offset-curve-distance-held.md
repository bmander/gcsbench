+++
title = "An offset curve held at its distance while the gap is edited"
task = "edit"
tags = ["offset", "NURBS curve", "distance", "tangent"]
sends = ["gap"]
size = 80
frames = 32
exact = "the outer arc is concentric, radius 30 + gap, poles on the axes and the diagonal"
holds = [
  "x(Q0) - x(nearest(low, Q0)) = gap",
  "nearest(high, R) = R",
  "dot(R - nearest(low, R), unit(R)) = gap",
  "x(R) = y(R)",
  "y(Q2) - y(nearest(low, Q2)) = gap",
  "y(Q0) = 0",
  "x(Q2) = 0",
  "x(Q1) = y(Q1)",
  "dot(tangent(low, nearest(low, R)), unit(R - nearest(low, R))) = 0",
]

[shapes.low]
degree = 2
poles = [[30, 0], [30, 30], [0, 30]]
weights = [1, 0.7071067811865476, 1]

[shapes.high]
degree = 2
poles = ["Q0", "Q1", "Q2"]
weights = [1, 0.7071067811865476, 1]

[let]
gap = "5 + 10*s"
r_out = "30 + gap"

[answer]
Q0 = ["r_out", 0]
Q1 = ["r_out", "r_out"]
Q2 = [0, "r_out"]
R = ["r_out/sqrt(2)", "r_out/sqrt(2)"]
+++

The lower curve is held: a quarter circle of radius 30 about the origin, written as a
rational quadratic Bézier with poles $(30, 0)$, $(30, 30)$ and $(0, 30)$ and weights
$1$, $\sqrt{2}/2$, $1$.

Above it is a second rational quadratic, poles $Q_0$, $Q_1$, $Q_2$, same weights,
held as the first curve's offset: the end poles $Q_0$ and $Q_2$ and the curve point $R$ on the diagonal each stand at
outward normal distance `gap` from the lower curve, $Q_0$ on the x axis, $Q_2$ on the y axis
and $Q_1$ on the diagonal, with the offset direction at $R$ perpendicular to the lower
curve there. Offset is
the condition, not the construction: nothing says the upper curve is a circle.

The gap is edited from 5 to 15. Find the poles.
