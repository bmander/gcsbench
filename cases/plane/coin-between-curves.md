+++
title = "A coin between two curves"
task = "solve"
tags = ["NURBS curve", "tangent", "circle"]
size = 80
exact = "O = (37, 49.55)"
holds = [
  "nearest(low, P) = P",
  "nearest(high, Q) = Q",
  "dist(O, P) = 12.5",
  "dist(O, Q) = 12.5",
  "dot(tangent(low, P), unit(O - P)) = 0",
  "dot(tangent(high, Q), unit(O - Q)) = 0",
]

[shapes.low]
degree = 3
poles = [[0, 0], [26, 35], [55, 47], [81, 13]]
weights = [1, 3, 3, 1]

[shapes.high]
degree = 3
poles = [[-4.2, 25.35], [23.8, 72.35], [56.8, 61.35], [88.8, 2.35]]
weights = [1, 3, 3, 1]

[start]
O = [45, 46]
P = [50, 36]
Q = [48, 57]

[answer]
P = [40.5, 37.55]
Q = [40.5, 61.55]
O = [37, 49.55]

[draw]
circles = [["O", 12.5]]
+++

Two cubic NURBS curves are held, each with the weights 1, 3, 3 and 1. The lower has the poles $(0, 0)$, $(26, 35)$, $(55, 47)$ and
$(81, 13)$; the upper has $(-4.2, 25.35)$, $(23.8, 72.35)$, $(56.8, 61.35)$ and $(88.8, 2.35)$.

A coin of radius 12.5 lies between them and touches both: the lower curve at $P$, on its upper side, and the upper at $Q$, on its lower
side. Find the coin's center $O$ and the points $P$ and $Q$.
