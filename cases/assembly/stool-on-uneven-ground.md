+++
title = "A three-legged stool on uneven ground"
task = "solve"
tags = ["NURBS surface", "point on surface", "rigid part"]
size = 100
exact = "tilted twice, each time by the angle of sine 0.28, with its middle 60 up"
holds = [
  "x(at(stool, 0, 0, 0)) = 48",
  "y(at(stool, 0, 0, 0)) = 56",
  "y(along(stool, 1, 0, 0)) = 0",
  "nearest(ground, P) = P",
  "nearest(ground, Q) = Q",
  "nearest(ground, R) = R",
  "at(stool, 14.7, -44.832, -39.424) = P",
  "at(stool, -9.355, 0.3408, -55.9744) = Q",
  "at(stool, 35.185, 5.5824, -38.0032) = R",
]

[shapes.ground]
degrees = [2, 2]
poles = [
  [[0, 0, 8], [0, 48, 24], [0, 96, 0]],
  [[48, 0, 0], [48, 48, -16], [48, 96, 32]],
  [[96, 0, 16], [96, 48, 40], [96, 96, 8]],
]

[start]
stool = "frame([48, 56, 66], [1, 0, 0], [0, 1, 0])"
P = "at(stool, 14.7, -44.832, -39.424)"
Q = "at(stool, -9.355, 0.3408, -55.9744)"
R = "at(stool, 35.185, 5.5824, -38.0032)"

[answer]
stool = "frame([48, 56, 60], [0.96, 0, -0.28], [0.0784, 0.96, 0.2688])"
P = [48, 24, 7.5]
Q = [24, 72, 11.125]
R = [72, 72, 16.625]

[parts]
stool = [{ cylinder = [0, 0, 0, 0, 0, 4, 22] }, { cylinder = [0, 0, 0, 14.7, -44.832, -39.424, 1.5] }, { cylinder = [0, 0, 0, -9.355, 0.3408, -55.9744, 1.5] }, { cylinder = [0, 0, 0, 35.185, 5.5824, -38.0032, 1.5] }]
+++

A stool is one rigid part. Its three feet are the points $(14.7, -44.832, -39.424)$, $(-9.355, 0.3408, -55.9744)$ and
$(35.185, 5.5824, -38.0032)$ of its own frame.

The ground is one patch of a surface, quadratic both ways, with no weights, and is held. Its poles stand at the heights

| | y = 0 | y = 48 | y = 96 |
|---|---|---|---|
| x = 0 | 8 | 24 | 0 |
| x = 48 | 0 | -16 | 32 |
| x = 96 | 16 | 40 | 8 |

The stool stands with all three feet on the ground, at $P$, $Q$ and $R$ in the order above. Its own origin is above $(48, 56)$, and its own x axis
has no part along the world's y axis: it points toward positive x, up or down. Find where the stool stands, and its feet.

The start holds it level, with the feet off the ground.
