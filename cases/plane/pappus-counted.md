+++
title = "Nine points on nine lines, by Pappus' theorem"
task = "diagnose"
tags = ["point on line", "over-constrained", "theorem"]
size = 100
exact = "nine incidences of rank 8, on seven free points"

[diagnosis]
freedoms = 6
redundant = true
conflict = false

[start]
A = [0, 0]
B = [40, 0]
C = [100, 0]
D = [10, 60]
E = [50, 70]
F = [90, 80]
X = "meet(A, E, D, B)"
Y = "meet(A, F, D, C)"
Z = "meet(B, F, E, C)"

[draw]
lines = [["A", "C"], ["D", "F"], ["A", "E"], ["D", "B"], ["A", "F"], ["D", "C"], ["B", "F"], ["E", "C"], ["X", "Z"]]
+++

Nine points in the plane, of which $A = (0, 0)$ and $B = (40, 0)$ are held. All that is said of the others is
which are in line:

- $C$ is on the line $AB$, and $F$ on the line $DE$;
- $X$ is on $AE$ and on $DB$;
- $Y$ is on $AF$ and on $DC$;
- $Z$ is on $BF$ and on $EC$;
- $Z$ is on the line $XY$.

The start is a true position of the figure. By Pappus' theorem the last statement follows from the
others. So $C$ and $F$ may slide, $D$ and $E$ go anywhere, and the rest follow: six freedoms, one statement
too many, and nothing in conflict.
