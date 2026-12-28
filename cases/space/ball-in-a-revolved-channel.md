+++
title = "A ball rolled round a revolved channel"
task = "move"
tags = ["NURBS surface", "revolution", "tangent", "sphere"]
sends = ["bx", "by"]
size = 80
frames = 48
exact = "the ball's center is a radius in from the wall along its normal at T, at the channel's widest ring"
holds = [
  "x(O) = bx",
  "y(O) = by",
  "z(O) = 20",
  "nearest(channel, T) = T",
  "dist(O, T) = 5",
  "dist(O, nearest(channel, O)) = 5",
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
bx = "28.75*cos(theta)"
by = "28.75*sin(theta)"

[answer]
O = "[bx, by, 20]"
T = "[33.75*cos(theta), 33.75*sin(theta), 20]"

[draw]
balls = [["O", 5]]
trace = ["T", "O"]
+++

A channel wall is a surface of revolution about the z axis, held. Its generatrix is the cubic
B-spline with poles $(30, 0)$, $(33.5, 10)$, $(34, 20)$, $(33.5, 30)$ and $(30, 40)$ in
(radius, z) on clamped uniform knots, so the wall is widest, radius 33.75, at $z = 20$. Round
the axis the surface is the exact rational circle: nine poles a quarter turn apart in the
usual pattern, the diagonal poles weighing $\sqrt{2}/2$.

A ball of radius 5 rests inside the channel, touching the wall at $T$. Its center $O$ is taken
once round the axis at height $z = 20$: its place seen from above, $(b_x, b_y)$, is given each
frame, on the circle of radius 28.75, and the ball stays on the wall.
