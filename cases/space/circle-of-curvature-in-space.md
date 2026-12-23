+++
title = "The circle of curvature of a wire in space"
task = "solve"
tags = ["NURBS curve", "curvature", "osculating plane"]
size = 80
exact = "P = (26.95, 33.8, 21), at the middle of the wire's parameter, with C a radius of curvature along the wire's normal"
holds = [
  "z(C) = 21",
  "nearest(wire, P) = P",
  "dot(tangent(wire, P), unit(C - P)) = 0",
  "dot(binormal(wire, P), unit(C - P)) = 0",
  "dist(P, C) = 1/curvature(wire, P)",
]

[shapes.wire]
degree = 3
poles = [[0, 0, 0], [0, 41, 28], [52, 36, 14], [71, -17, 42]]
weights = [1, 3, 3, 1]

[let]
middle = "curve(wire, 0.5)"

[start]
P = [20, 32, 20]
C = [20, 5, 15]

[answer]
P = "middle"
C = "middle + cross(binormal(wire, middle), tangent(wire, middle))/curvature(wire, middle)"

[draw]
lines = [["P", "C"]]
+++

A wire in space is a cubic NURBS curve, and is held. Its poles are $(0, 0, 0)$, $(0, 41, 28)$, $(52, 36, 14)$ and $(71, -17, 42)$,
with the weights 1, 3, 3 and 1: one span, with no knots inside it.

At each of its points the wire has a circle of curvature, which touches it, lies in the plane the wire is turning in, and has
its curvature. Find the point $P$ of the wire whose circle has its center $C$ at the height 21, and find $C$. The one
wanted is near the middle of the wire.
