+++
title = "The ball that just fits the hollow"
task = "solve"
tags = ["NURBS surface", "principal curvature", "normal", "sphere"]
size = 80
exact = "at T the hollow bends to a radius of 25 one way and to 195.3125 the other"
holds = [
  "nearest(hollow, T) = T",
  "y(T) = 30",
  "x(curvatures(hollow, T)) = 1/25",
  "O = T + 25*normal(hollow, T)",
]

[shapes.hollow]
degrees = [2, 2]
poles = [
  [[0, 0, -38.38], [0, 30, 38.3], [0, 60, 43.7]],
  [[40, 0, -25.5], [40, 30, -29.46], [40, 60, 10.5]],
  [[80, 0, 101.3], [80, 30, 16.7], [80, 60, 91.22]],
]

[start]
T = [30, 30, 12]
O = [28, 26, 36]

[answer]
T = [40, 30, 10]
O = [31, 18, 30]

[draw]
balls = [["O", 25]]
lines = [["O", "T"]]
+++

A hollow is one patch of a Bézier surface, of the second degree both ways. Its nine poles stand over a grid, at the heights

| | y = 0 | y = 30 | y = 60 |
|---|---|---|---|
| x = 0 | -38.38 | 38.3 | 43.7 |
| x = 40 | -25.5 | -29.46 | 10.5 |
| x = 80 | 101.3 | 16.7 | 91.22 |

A round-nosed cutter, a ball of radius 25, is to finish it. It goes over the line $y = 30$ from $x = 0$, and touches the hollow
from above at the point $T$ of that pass, its center $O$ on the normal there. The hollow gets tighter as it goes. The cutter fits
as long as the surface bends, in every direction, to a radius of at least its own.

Find $T$ where that ends: where the greater of the hollow's two principal curvatures is 1/25. Neither of the two is along the
pass. Find $O$ as well.
