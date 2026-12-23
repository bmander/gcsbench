+++
title = "A rectangle with round corners, dragged by one of them"
task = "drag"
drag = "M"
tags = ["tangent", "horizontal", "vertical", "near-degenerate"]
sends = ["px", "py"]
size = 60
frames = 40
exact = "every center and end square with M"
holds = [
  "K = [0, 0]",
  "y(A) - y(B) = 0",
  "x(C) - x(D) = 0",
  "y(E) - y(F) = 0",
  "x(G) - x(H) = 0",
  "dist(K, A) = 5",
  "dist(L, B) = 5",
  "dist(L, C) = 5",
  "dist(M, D) = 5",
  "dist(M, E) = 5",
  "dist(N, F) = 5",
  "dist(N, G) = 5",
  "dist(K, H) = 5",
  "off(K, A, B) = 5",
  "off(L, A, B) = 5",
  "off(L, C, D) = 5",
  "off(M, C, D) = 5",
  "off(M, E, F) = 5",
  "off(N, E, F) = 5",
  "off(N, G, H) = 5",
  "off(K, G, H) = 5",
]

[let]
px = "20.5 + 20*cos(2*pi*s)"
py = "15.5 + 15*sin(2*pi*s)"

[answer]
K = [0, 0]
L = ["px", 0]
M = ["px", "py"]
N = [0, "py"]
A = [0, -5]
B = ["px", -5]
C = ["px + 5", 0]
D = ["px + 5", "py"]
E = ["px", "py + 5"]
F = [0, "py + 5"]
G = [-5, "py"]
H = [-5, 0]

[draw]
lines = [["A", "B"], ["C", "D"], ["E", "F"], ["G", "H"]]
circles = [["K", 5], ["L", 5], ["M", 5], ["N", 5]]
trace = ["M"]
+++

The sketch every CAD user draws first: a rectangle whose corners are rounded with a radius of 5. Going round
it anticlockwise, the bottom side is $AB$, the right $CD$, the top $EF$ and the left $GH$. The bottom and the top
are horizontal, the left and the right vertical.

The corners are arcs of radius 5, each running into its two sides without a kink: about $K$ from $H$ to $A$,
about $L$ from $B$ to $C$, about $M$ from $D$ to $E$ and about $N$ from $F$ to $G$. $K$, the lower left, is held at
the origin. The width and the height are free.

A pointer drags $M$, the center of the upper right corner, once round an ellipse about $(20.5, 15.5)$, anticlockwise
from $(40.5, 15.5)$, reaching 20 to either side and 15 up and down. On its way the height of the
straight sides, and then their width, comes down to half a unit, and the rectangle must come out of it
the same way round.
