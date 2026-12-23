+++
title = "Two rods pulled straight"
task = "diagnose"
tags = ["distance", "near-singular", "second order"]
size = 10
exact = "two circles that touch have one point in common"

[diagnosis]
freedoms = 0
conflict = false

[start]
A = [0, 0]
B = [10, 0]
C = [6, 0]

[draw]
lines = [["A", "C"], ["C", "B"]]
+++

Two rods are pinned to the ground at $A = (0, 0)$ and $B = (10, 0)$ and to each other at $C$. $AC$ is 6 long and
$CB$ is 4, so they lie straight, end to end, and can only just reach.

Nothing moves. But to first order it does: where it stands, $C$ could begin to go up or down without either rod
noticing, and the two equations have the rank of one. A count by rank says that there is a freedom left. There is
none, since the circles that $C$ must lie on touch at one point. The two distances do not conflict.
