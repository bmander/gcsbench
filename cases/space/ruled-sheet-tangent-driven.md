+++
title = "A ruled sheet tangent to a revolved wall, driven round it"
task = "move"
tags = ["NURBS surface", "revolution", "tangent", "ruled"]
sends = ["mx", "my"]
size = 80
frames = 48
exact = "the sheet leaves the wall along the generatrix tangent, slope 0.16, at z 11.875"
holds = [
  "nearest(channel, A) = A",
  "nearest(channel, B) = B",
  "z(A) = 11.875",
  "z(B) = 11.875",
  "dist(A, B) = 13.186676831522188",
  "x(A) + x(B) = mx",
  "y(A) + y(B) = my",
  "dist(A, A2) = 10",
  "dist(B, B2) = 10",
  "dot(normal(channel, A), unit(A2 - A)) = 0",
  "dot(normal(channel, B), unit(B2 - B)) = 0",
  "z(A2) = 21.74940631916705",
  "z(B2) = 21.74940631916705",
  "dist(A2, B2) = 13.81443417405897",
]

[shapes.channel]
degrees = [3, 2]
knots = [[0, 0, 0, 0, 0.5, 1, 1, 1, 1], [0, 0, 0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1, 1, 1]]
poles = [
  [[30, 0, 0], [30, 30, 0], [0, 30, 0], [-30, 30, 0], [-30, 0, 0], [-30, -30, 0], [0, -30, 0], [30, -30, 0], [30, 0, 0]],
  [[33.5, 0, 10], [33.5, 33.5, 10], [0, 33.5, 10], [-33.5, 33.5, 10], [-33.5, 0, 10], [-33.5, -33.5, 10], [0, -33.5, 10], [33.5, -33.5, 10], [33.5, 0, 10]],
  [[34, 0, 20], [34, 34, 20], [0, 34, 20], [-34, 34, 20], [-34, 0, 20], [-34, -34, 20], [0, -34, 20], [34, -34, 20], [34, 0, 20]],
  [[33.5, 0, 30], [33.5, 33.5, 30], [0, 33.5, 30], [-33.5, 33.5, 30], [-33.5, 0, 30], [-33.5, -33.5, 30], [0, -33.5, 30], [33.5, -33.5, 30], [33.5, 0, 30]],
  [[30, 0, 40], [30, 30, 40], [0, 30, 40], [-30, 30, 40], [-30, 0, 40], [-30, -30, 40], [0, -30, 40], [30, -30, 40], [30, 0, 40]],
]
weights = [[1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1], [1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1], [1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1], [1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1], [1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1]]

[let]
theta = "2*pi*s"
mx = "65.05191910421242*cos(theta)"
my = "65.05191910421242*sin(theta)"

[answer]
A = "[33.1875*cos(theta - 0.2), 33.1875*sin(theta - 0.2), 11.875]"
B = "[33.1875*cos(theta + 0.2), 33.1875*sin(theta + 0.2), 11.875]"
A2 = "[34.76740501106673*cos(theta - 0.2), 34.76740501106673*sin(theta - 0.2), 21.74940631916705]"
B2 = "[34.76740501106673*cos(theta + 0.2), 34.76740501106673*sin(theta + 0.2), 21.74940631916705]"

[draw]
lines = [["A", "B"], ["B", "B2"], ["B2", "A2"], ["A2", "A"]]
trace = ["A", "A2"]
+++

A channel wall is a surface of revolution about the z axis, held. Its generatrix is the cubic
B-spline with poles $(30, 0)$, $(33.5, 10)$, $(34, 20)$, $(33.5, 30)$ and $(30, 40)$ in
(radius, z) on clamped uniform knots. At $z = 11.875$ the wall is radius 33.1875 and the
generatrix slopes outward at $dr/dz = 0.16$. Round the axis the surface is the exact
rational circle: nine poles a quarter turn apart in the usual pattern, the diagonal poles
weighing $\sqrt{2}/2$.

A ruled sheet stands on the wall. Its foot edge is the arc from $A$ to $B$ on the wall at
$z = 11.875$, the two angles 0.4 radians apart, chord $2 \cdot 33.1875 \sin 0.2$. The sheet
leaves the wall tangent to it: the rulings $AA_2$ and $BB_2$, each 10 long, lie in the
wall's tangent planes at $A$ and $B$, perpendicular to the wall normals there. Each ruling
also lies in the meridian plane through its foot and the axis. It points upward, following
the generatrix tangent with slope 0.16 to $z = 21.74940631916705$. The free edge $A_2B_2$
keeps its chord.

The sheet is driven once round the wall. What is given each frame is $(m_x, m_y)$, twice
the midpoint of $AB$ seen from above, turning on a circle of radius
$2 \cdot 33.1875 \cos 0.2$. Tangency is held under the motion, not rebuilt at each frame.
