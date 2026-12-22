+++
title = "A right angle the three sides rule out"
task = "diagnose"
tags = ["diagnosis", "conflict"]
size = 6
exact = "3² + 4² ≠ 6²"

[start]
A = [0, 0]
B = [2.8, 0]
C = [3.1, 3.7]

[diagnosis]
conflict = true

[draw]
lines = [["A", "B"], ["B", "C"], ["C", "A"]]
+++

A triangle $ABC$ with $A$ held at the origin and $AB$ horizontal. Its sides are $AB = 3$, $BC = 4$ and
$AC = 6$, and $AB$ is perpendicular to $BC$.

With the right angle at $B$ and those two sides, $AC$ would be 5. No triangle meets all four
statements: they conflict, and that is the answer. How a solver counts the freedoms of a drawing
that cannot exist is its own affair, and is not graded.
