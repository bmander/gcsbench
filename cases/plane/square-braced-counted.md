+++
title = "A square braced twice, its diagonals rounded"
task = "diagnose"
tags = ["distance", "over-constrained", "tolerance"]
size = 15
exact = "the diagonals of a rhombus of side 10 have squares that add to 400, and 2 × 14.14² is 399.88"

[diagnosis]
conflict = true

[start]
A = [0, 0]
B = [10, 0]
C = [10, 10]
D = [0, 10]

[draw]
lines = [["A", "B"], ["B", "C"], ["C", "D"], ["D", "A"], ["A", "C"], ["B", "D"]]
+++

A square $ABCD$ of side 10, $A$ held at the origin and $AB$ horizontal. Its four sides are dimensioned at 10,
and both of its diagonals at 14.14, which is how a drawing would round $10\sqrt2 = 14.1421\ldots$

Four sides and one diagonal settle the figure, and leave the other diagonal 14.1442. The two dimensions
disagree by 0.004, and a solver should say that they conflict.
