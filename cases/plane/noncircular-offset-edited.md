+++
title = "A cubic approximation of a noncircular offset, with the distance edited"
task = "edit"
tags = ["offset", "NURBS curve", "distance", "approximation"]
sends = ["gap"]
size = 32
frames = 32
exact = "a cubic Hermite fit to the endpoint positions and parameter derivatives of the outward offset"
holds = [
  "P0 = [0, gap]",
  "P3 = [30 - 0.1*gap/sqrt(1.01), 1.5 + gap/sqrt(1.01)]",
  "3*(P1-P0) = [30 - 0.1*gap, 0]",
  "3*(P3-P2) = [30 - 0.1*gap/1.01**1.5, 3 - 0.01*gap/1.01**1.5]",
  "0.000025 >= dist(curve(high, {i+1}/10), curve(low, {i+1}/10) + gap*turn90(tangent(low, curve(low, {i+1}/10))))",
]

[repeat]
i = 9

[shapes.low]
degree = 2
poles = [[0, 0], [15, 0], [30, 1.5]]

[shapes.high]
degree = 3
poles = ["P0", "P1", "P2", "P3"]

[let]
gap = "0.5 + 1.5*s"

[answer]
P0 = "[0, gap]"
P1 = "P0 + [30 - 0.1*gap, 0]/3"
P3 = "[30 - 0.1*gap/sqrt(1.01), 1.5 + gap/sqrt(1.01)]"
P2 = "P3 - [30 - 0.1*gap/1.01**1.5, 3 - 0.01*gap/1.01**1.5]/3"
+++

The source is the parabolic arc $c(t)=(30t,1.5t^2)$ for $0\le t\le1$.
Edit the distance from 0.5 to 2 on the left of the oriented curve.
Return a cubic Bézier with the same endpoint positions and parameter
derivatives as $c(t)+\mathrm{gap}\,n(t)$, where $n$ is the left unit normal.
The positive offset is on the regular portion of the curve throughout this edit.

The approximation family is fixed by those four vector conditions.
Interior samples are independent of the endpoint fit and must be within
0.000025 of the exact normal offsets at the same parameters.
