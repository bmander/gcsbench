+++
title = "Every line that touches four spheres"
task = "diagnose"
tags = ["sphere", "tangent", "line", "every solution"]
size = 100
exact = "twelve, the most that four equal spheres can have when their centers are not in one plane"

[diagnosis]
solutions = 12

[start]
A = [20, 20, 20]
B = [20, -20, -20]
C = [-20, 20, -20]
D = [-20, -20, 20]
P = [4, -22, 18]
Q = [40, 5, 25]

[draw]
balls = [["A", 29], ["B", 29], ["C", 29], ["D", 29]]
lines = [["P", "Q"]]
+++

Four spheres of radius 29 are held, with their centers at

$A = (20, 20, 20)$, $B = (20, -20, -20)$, $C = (-20, 20, -20)$ and $D = (-20, -20, 20)$,

which are the corners of a regular tetrahedron. The spheres are only surfaces, and cut one another.

A straight line touches all four of them: it is 29 from each of the centers. It runs on both ways without end, and two lines are the same if they have the
same points. The start gives one near a solution, by the points $P$ and $Q$ on it.

How many such lines are there?

Four numbers settle a line, and four spheres are four conditions, so there are finitely many. The number of them is never more than twelve for equal spheres
whose centers are not in one plane, as Macdonald, Pach and Theobald showed in 2001. Here all twelve are real.
