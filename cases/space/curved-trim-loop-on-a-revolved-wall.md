+++
title = "A curved trim loop driven around a revolved wall"
task = "move"
tags = ["NURBS surface", "revolution", "trim"]
sends = ["mx", "my"]
size = 80
frames = 48
exact = "two rational circular arcs and two cubic meridians, sharing endpoints and turning together"
holds = [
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
  "unit([x(A), y(A)]) = unit([x(D), y(D)])",
  "unit([x(B), y(B)]) = unit([x(C), y(C)])",
  "dot(cross(unit(A - B), [0, 0, 1]), unit([mx, my, 0])) = -1",
  "z(curve(top, {i+1}/6)) = 20",
  "z(curve(basearc, {i+1}/6)) = 0",
  "nearest(channel, curve(top, {i+1}/6)) = curve(top, {i+1}/6)",
  "nearest(channel, curve(basearc, {i+1}/6)) = curve(basearc, {i+1}/6)",
  "nearest(channel, curve(rightside, {i+1}/6)) = curve(rightside, {i+1}/6)",
  "nearest(channel, curve(leftside, {i+1}/6)) = curve(leftside, {i+1}/6)",
  "unit([x(curve(rightside, {i+1}/6)), y(curve(rightside, {i+1}/6))]) = unit([x(B), y(B)])",
  "unit([x(curve(leftside, {i+1}/6)), y(curve(leftside, {i+1}/6))]) = unit([x(A), y(A)])",
  "z(curve(leftside, {i+1}/6)) = 30*({i+1}/6) - 15*({i+1}/6)**2 + 5*({i+1}/6)**3",
  "z(curve(rightside, {i+1}/6)) = 30*(1-{i+1}/6) - 15*(1-{i+1}/6)**2 + 5*(1-{i+1}/6)**3",
  "nearest(channel, A) = A",
  "nearest(channel, B) = B",
  "nearest(channel, C) = C",
  "nearest(channel, D) = D",
]

[repeat]
i = 5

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

[shapes.top]
degree = 2
poles = ["A", "Mtop", "B"]
weights = [1, 0.9800665778412416, 1]

[shapes.rightside]
degree = 3
poles = ["B", "R2", "R1", "C"]

[shapes.basearc]
degree = 2
poles = ["C", "Mbase", "D"]
weights = [1, 0.9800665778412416, 1]

[shapes.leftside]
degree = 3
poles = ["D", "L1", "L2", "A"]

[let]
theta = "2*pi*s"
mx = "2*33.75*cos(0.2)*cos(theta)"
my = "2*33.75*cos(0.2)*sin(theta)"
lhs = "[cos(theta - 0.2), sin(theta - 0.2), 0]"
rhs = "[cos(theta + 0.2), sin(theta + 0.2), 0]"
middle = "[cos(theta), sin(theta), 0]"

[answer]
A = "33.75*lhs + [0, 0, 20]"
B = "33.75*rhs + [0, 0, 20]"
C = "30*rhs"
D = "30*lhs"
Mtop = "(33.75/cos(0.2))*middle + [0, 0, 20]"
Mbase = "(30/cos(0.2))*middle"
R2 = "33.75*rhs + [0, 0, 15]"
R1 = "33.5*rhs + [0, 0, 10]"
L1 = "33.5*lhs + [0, 0, 10]"
L2 = "33.75*lhs + [0, 0, 15]"

[draw]
trace = ["A", "B", "C", "D"]
+++

Close a trim loop on the channel wall. Return the four corners and the six interior
poles of the four curves, walked in order A → B → C → D → A. At heights 20 and 0,
the ends are separated by 0.4 radians and joined by the shorter rational circular
arcs. Each upper and lower meridian corner has the same oriented azimuth.

The circular arcs have middle weight $\cos(0.2)$. The two meridian curves are
cubic Béziers from the lower knot span of the wall: their interior poles have
(radius, height) $(33.5,10)$ and $(33.75,15)$ from the bottom up. The endpoints
are shared by construction. The grader checks direction and the lifted curve
interiors as the loop crosses the wall's angular seam.
