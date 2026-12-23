+++
title = "A girder of ninety-nine triangles, curled up"
task = "move"
tags = ["distance", "chain", "large"]
sends = ["w"]
size = 500
frames = 20
exact = "each joint the apex of the triangle before it"
holds = [
  "P0 = [0, 0]",
  "y(P2) = 0",
  "dist(P0, P1) = 10",
  "dist(P0, P2) = 10",
  "dist(P1, P2) = 10",
  "dist(P{2*i+1}, P{2*i+3}) = w",
  "dist(P{2*i+2}, P{2*i+3}) = 10",
  "dist(P{2*i+2}, P{2*i+4}) = 10",
  "dist(P{2*i+3}, P{2*i+4}) = 10",
]

[repeat]
i = 49

[let]
w = "10 - 0.6*s"

[answer]
P0 = [0, 0]
P2 = [10, 0]
P1 = "apex(P0, P2, 10, 10)"
"P{2*i+3}" = "apex(P{2*i+1}, P{2*i+2}, w, 10)"
"P{2*i+4}" = "apex(P{2*i+3}, P{2*i+2}, 10, 10)"

[draw]
lines = [["P0", "P1"], ["P0", "P2"], ["P1", "P2"], ["P{2*i+1}", "P{2*i+3}"], ["P{2*i+2}", "P{2*i+3}"], ["P{2*i+2}", "P{2*i+4}"], ["P{2*i+3}", "P{2*i+4}"]]
trace = ["P100"]
+++

A straight girder of equal triangles, 101 joints and 199 rods. The joints $P_0, P_2, \ldots, P_{100}$ are its bottom
chord and $P_1, P_3, \ldots, P_{99}$ its top. $P_0$ is held at the origin and $P_2$ is on the x axis, to the right.

Every joint is tied to the next by a rod of 10, $P_0P_1, P_1P_2, \ldots$, and every joint of the bottom chord to
the next of the bottom by a rod of 10. The rods of the top chord, $P_1P_3, P_3P_5, \ldots, P_{97}P_{99}$, all have
the length $w$, which runs from 10 down to 9.4.

As the top shortens the girder curls up and over, through half a turn, and its far end
travels some 500. No triangle turns over: the top chord stays on the left of the bottom one, going from
$P_0$ to $P_{100}$.
