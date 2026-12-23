+++
title = "A board laid on a bent pipe"
task = "solve"
tags = ["swept surface", "tangent plane", "Bézier curve"]
size = 100
exact = "the pipe's middle stays below the board, and comes up to 8 from it at a quarter and at three quarters"
holds = [
  "nearest(middle, S1) = S1",
  "nearest(middle, S2) = S2",
  "dist(S1, T1) = 8",
  "dist(S2, T2) = 8",
  "angle(T1 - S1, tangent(middle, S1)) = pi/2",
  "angle(T2 - S2, tangent(middle, S2)) = pi/2",
  "angle(T1 - S1, T2 - T1) = pi/2",
  "angle(T1 - S1, [40, 52, 36] - T1) = pi/2",
  "angle(T2 - S2, T1 - S1) = 0",
]

[shapes.middle]
degree = 4
pipe = 8
poles = [
  [0, -0.336, 1.152],
  [20, 15.6, 35.8],
  [45, 60.848, 5.664],
  [70, 10.8, 34.4],
  [100, 42.864, 13.752],
]

[let]
up = "[0, -0.28, 0.96]"

[start]
S1 = [26, 6, 4]
T1 = [26, 4, 12]
S2 = [70, 10, 5]
T2 = [72, 9, 13]

[answer]
S1 = "curve(middle, 0.25)"
T1 = "S1 + 8*up"
S2 = "curve(middle, 0.75)"
T2 = "S2 + 8*up"

[draw]
lines = [["S1", "T1"], ["S2", "T2"], ["T1", "T2"], ["T1", [40, 52, 36]], ["T2", [40, 52, 36]]]
+++

A pipe of radius 8 is bent. The curve its middle follows is a Bézier curve of the fourth degree, with the poles

$(0, -0.336, 1.152)$, $(20, 15.6, 35.8)$, $(45, 60.848, 5.664)$, $(70, 10.8, 34.4)$, $(100, 42.864, 13.752)$.

A flat board is laid on top of it. The board goes through the point $(40, 52, 36)$ and touches the pipe in two places, at
$T_1$ and, farther along the pipe, at $T_2$. Nowhere does it cut into the pipe. $S_1$ and $S_2$ are the points of the pipe's middle nearest to those. Find the four points.
