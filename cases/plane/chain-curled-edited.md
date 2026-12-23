+++
title = "A chain of twelve links, rolled up in one step"
task = "edit"
tags = ["angle", "distance", "chain"]
sends = ["a"]
size = 120
exact = "each link turned by a from the last"
holds = [
  "P0 = [0, 0]",
  "y(P1) = 0",
  "dist(P{i}, P{i+1}) = 10",
  "angle(P{i%11+1} - P{i%11}, P{i%11+2} - P{i%11+1}) = a",
]

[repeat]
i = 12

[let]
a = "rad(5 + 25*s)"

[answer]
P0 = [0, 0]
"P{i+1}" = "P{i} + [10*cos({i}*a), 10*sin({i}*a)]"

[draw]
lines = [["P{i}", "P{i+1}"]]
+++

Twelve links of 10 are joined end to end, from $P_0$ to $P_{12}$. $P_0$ is held at the origin and the first
link lies along the x axis, to the right. Each link after it is turned from the one before by the same
angle $a$, anticlockwise, given in radians.

At first $a$ is 5° and the chain is a shallow arc. It is then changed to 30°, all at once: the chain rolls up
into a regular twelve-sided polygon, and $P_{12}$ comes round to $P_0$.
