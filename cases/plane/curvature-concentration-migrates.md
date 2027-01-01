+++
title = "Curvature concentration driven from one end to the other"
task = "edit"
tags = ["NURBS curve", "curvature", "tangent", "G1"]
sends = ["a_len"]
size = 80
frames = 32
exact = "handles a and 40 - a; end curvatures 2/(3a) and 2/(3(40 - a)), exchanging places"
holds = [
  "J = [0, 0]",
  "K = [40, 40]",
  "tangent(closure, J) = [1, 0]",
  "tangent(closure, K) = [0, 1]",
  "curvature(closure, J) = 2/(3*a_len)",
  "curvature(closure, K) = 2/(3*(40 - a_len))",
]

[shapes.closure]
degree = 3
poles = ["J", "A", "B", "K"]

[let]
a_len = "10 + 20*s"

[answer]
J = [0, 0]
A = ["a_len", 0]
B = [40, "a_len"]
K = [40, 40]

[draw]
lines = [["J", "A"], ["K", "B"]]
+++

A cubic Bézier curve, with poles $J$, $A$, $B$ and $K$, runs from $J = (0, 0)$ to
$K = (40, 40)$, leaving $J$ in the direction $(1, 0)$ and arriving at $K$ in the
direction $(0, 1)$. Both endpoints and both directions are held.

What is driven is the balance of curvature at the two ends. At first the handle at $J$ is
10 long and the handle at $K$ is 30 long, so the curvature at $J$ is $1/15$ and
at $K$ is $1/45$: the bend is concentrated at $J$. The dimension `a_len`, the
length of the handle at $J$, is changed from 10 to 30, and the end curvatures
are held at $2/(3 a)$ at $J$ and $2/(3(40 - a))$ at $K$ throughout, so the two
handles trade lengths and the concentration of curvature migrates from $J$ to
$K$, the curvatures exchanging values. Find the poles $A$ and $B$.
