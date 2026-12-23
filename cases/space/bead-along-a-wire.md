+++
title = "A bead at a given length along a wire"
task = "move"
tags = ["NURBS curve", "curve length"]
sends = ["length"]
size = 100
frames = 40
exact = "the length of the wire up to the bead, worked out beforehand"
holds = [
  "nearest(wire, P) = P",
  "span(wire, [0, 0, 0], P) = length",
]

[let]
bead = "curve(wire, 0.1 + 2.8*s)"
length = "span(wire, [0, 0, 0], bead)"

[shapes.wire]
degree = 3
poles = [[0, 0, 0], [10, 40, 0], [50, 50, 30], [80, 10, 60], [60, -20, 20], [100, 0, 0]]
weights = [1, 1, 2, 1, 1.5, 1]
knots = [0, 0, 0, 0, 1, 2, 3, 3, 3, 3]

[answer]
P = "bead"

[draw]
trace = ["P"]
+++

A wire in space is a cubic NURBS curve, and is held. Its poles are $(0, 0, 0)$, $(10, 40, 0)$, $(50, 50, 30)$, $(80, 10, 60)$,
$(60, -20, 20)$ and $(100, 0, 0)$; the third has the weight 2, the fifth 1.5, and the others 1. Its knots are 0, 1, 2 and 3, the first and
the last four times each.

A bead $P$ slides on the wire. How far it has come, measured along the wire from the end at $(0, 0, 0)$, is given
each frame, and grows from about 12 to about 176.
