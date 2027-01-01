+++
title = "A loop held on a revolved wall, driven round it"
task = "move"
tags = ["NURBS surface", "revolution", "section", "trim"]
sends = ["mx", "my"]
size = 80
frames = 48
exact = "four points on the wall at z 0 and z 20, 0.4 rad apart, turning with the drive"
holds = [
  "nearest(channel, A) = A",
  "nearest(channel, B) = B",
  "nearest(channel, C) = C",
  "nearest(channel, D) = D",
  "z(A) = 20",
  "z(B) = 20",
  "z(C) = 0",
  "z(D) = 0",
  "dist(A, B) = 13.410179828666632",
  "dist(D, C) = 11.920159847703673",
  "dist(A, D) = 20.348525745124633",
  "dist(B, C) = 20.348525745124633",
  "x(A) + x(B) = mx",
  "y(A) + y(B) = my",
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
mx = "66.1544940042838*cos(theta)"
my = "66.1544940042838*sin(theta)"

[answer]
A = "[33.75*cos(theta - 0.2), 33.75*sin(theta - 0.2), 20]"
B = "[33.75*cos(theta + 0.2), 33.75*sin(theta + 0.2), 20]"
C = "[30*cos(theta + 0.2), 30*sin(theta + 0.2), 0]"
D = "[30*cos(theta - 0.2), 30*sin(theta - 0.2), 0]"

[draw]
lines = [["A", "B"], ["B", "C"], ["C", "D"], ["D", "A"]]
trace = ["A", "B"]
+++

A channel wall is a surface of revolution about the z axis, held. Its generatrix is the cubic
B-spline with poles $(30, 0)$, $(33.5, 10)$, $(34, 20)$, $(33.5, 30)$ and $(30, 40)$ in
(radius, z) on clamped uniform knots, so the wall is radius 30 at $z = 0$ and widest,
radius 33.75, at $z = 20$. Round the axis the surface is the exact rational circle: nine
poles a quarter turn apart in the usual pattern, the diagonal poles weighing $\sqrt{2}/2$.

Four points $A$, $B$, $C$, $D$ are the corners of a loop held on the wall, as a trim loop
is: every corner lies on the surface. $A$ and $B$ are at $z = 20$, $C$ and $D$ at $z = 0$,
$A$ above $D$ and $B$ above $C$ at the same angles, the two angles 0.4 radians apart.
The loop keeps its shape: the chord $AB$ is $2 \cdot 33.75 \sin 0.2$, the chord $DC$ is
$2 \cdot 30 \sin 0.2$, and each side $AD$ and $BC$ is $\sqrt{3.75^2 + 20^2}$.

The loop is driven once round the wall. What is given each frame is $(m_x, m_y)$, twice
the midpoint of $AB$ seen from above, turning on a circle of radius
$2 \cdot 33.75 \cos 0.2$. The corners stay on the wall and the loop does not distort.
