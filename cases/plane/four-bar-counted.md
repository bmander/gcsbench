+++
title = "How many freedoms a four-bar linkage has"
task = "diagnose"
tags = ["diagnosis", "linkage", "under-constrained"]
size = 65
exact = "4 unknowns − 3 lengths = 1"

[start]
A = [0, 0]
D = [40, 0]
B = [10, 0]
C = [43.3333333, 24.7767]

[diagnosis]
freedoms = 1
redundant = false
conflict = false

[draw]
lines = [["A", "D"], ["A", "B"], ["B", "C"], ["D", "C"]]
+++

Four rods pinned end to end: the ground from $A = (0, 0)$ to $D = (40, 0)$, both held, the crank $AB$,
10 long, the coupler $BC$, 35 long, and the rocker $DC$, 25 long. Nothing drives the crank.

Say how many freedoms are left, whether any statement says what the others already say, and whether
the statements conflict. The points $B$ and $C$ have four coordinates and three lengths hold them:
one freedom is left, nothing is said twice, and nothing conflicts.
