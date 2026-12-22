+++
title = "A right angle the three sides already make"
task = "diagnose"
tags = ["diagnosis", "redundant"]
size = 5
exact = "3² + 4² = 5²"

[start]
A = [0, 0]
B = [2.8, 0]
C = [3.1, 3.7]

[diagnosis]
freedoms = 0
redundant = true
conflict = false

[draw]
lines = [["A", "B"], ["B", "C"], ["C", "A"]]
+++

A triangle $ABC$ with $A$ held at the origin and $AB$ horizontal. Its sides are $AB = 3$, $BC = 4$ and
$AC = 5$, and $AB$ is perpendicular to $BC$.

By Pythagoras the three lengths already make the right angle at $B$. So the triangle is held, with no
freedom left; one of the four statements is redundant; and they do not conflict.
