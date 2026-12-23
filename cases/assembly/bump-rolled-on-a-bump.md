+++
title = "A freeform bump, rolled over its mirror image"
task = "move"
tags = ["rolling", "NURBS surface", "contact", "no slip"]
sends = ["px", "py"]
size = 120
frames = 48
exact = "the one bump stays the mirror image of the other in the plane where they touch"
holds = [
  "x(P) = px",
  "y(P) = py",
  "nearest(ground, P) = P",
  "nearest(under, into(rocker, P)) = into(rocker, P)",
  "normal(ground, P) = along(rocker, normal(under, into(rocker, P)))",
  "into(rocker, P) = [x(P), y(P), -z(P)]",
]

[shapes.ground]
degrees = [2, 2]
poles = [
  [[-60, -40, -46], [-60, 0, -18], [-60, 40, -38]],
  [[0, -40, -14], [0, 0, 26], [0, 40, -10]],
  [[60, -40, -36], [60, 0, -16], [60, 40, -50]],
]

[shapes.under]
degrees = [2, 2]
on = "rocker"
poles = [
  [[-60, -40, 46], [-60, 0, 18], [-60, 40, 38]],
  [[0, -40, 14], [0, 0, -26], [0, 40, 10]],
  [[60, -40, 36], [60, 0, 16], [60, 40, 50]],
]

[let]
px = "34*sin(2*pi*s)"
py = "22*sin(4*pi*s)"
on = "patch(ground, 0.5 + px/120, 0.5 + py/80)"
n = "normal(ground, on)"

[answer]
P = "on"
rocker = "frame(2*dot(n, on)*n, [1, 0, 0] - 2*x(n)*n, [0, 1, 0] - 2*y(n)*n)"

[parts]
rocker = [{ box = [-60, -40, 50, 60, 40, 56] }]

[draw]
trace = ["P"]
+++

The ground is one patch of a Bézier surface, of the second degree both ways, and bulges upward everywhere. Its nine poles
stand over a grid, at the heights

| | y = -40 | y = 0 | y = 40 |
|---|---|---|---|
| x = -60 | -46 | -18 | -38 |
| x = 0 | -14 | 26 | -10 |
| x = 60 | -36 | -16 | -50 |

A rigid part, the **rocker**, has the mirror image of this patch for its underside: in its own frame, the same poles with every
height's sign changed. It stands on the ground and touches it at one point, $P$.

At the start $P$ is over the origin, and touches the point of the rocker's underside that is under the origin of its own frame. The rocker's x
axis points as nearly along the world's as the slope there lets it: it is the mirror image of the ground in the plane that
touches both.

The rocker is rolled so that $P$ goes round a figure of eight, and each frame gives the place $(p_x, p_y)$ of $P$ on the plan. It neither
slips nor spins on the spot: $P$ goes the same way along both surfaces, and the rocker never turns about the normal there. Find
where the rocker stands, and $P$.
