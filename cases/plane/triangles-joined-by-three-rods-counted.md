+++
title = "Every way two triangles fit together on three rods"
task = "diagnose"
tags = ["distance", "every solution"]
size = 60
exact = "six ways with the triangle one way up and six with it turned over: twelve, the most there can be"

[diagnosis]
solutions = 12

[start]
A = [0, 0]
B = [46, 0]
C = [10, 46]
P = [11, 51]
Q = [-2, -2]
R = [44, 33]

[draw]
lines = [["A", "B"], ["B", "C"], ["C", "A"], ["P", "Q"], ["Q", "R"], ["R", "P"], ["A", "P"], ["B", "Q"], ["C", "R"]]
+++

Three points are held: $A = (0, 0)$, $B = (46, 0)$ and $C = (10, 46)$. Three others, $P$, $Q$ and $R$, are to be found, from six distances:

| | | |
|---|---|---|
| $PQ = 54$ | $QR = 46$ | $RP = 58$ |
| $AP = 52$ | $BQ = 58$ | $CR = 48$ |

Nothing is said of which way round $P$, $Q$ and $R$ go: the triangle they make may be turned over. The rods $AP$, $BQ$ and $CR$ may cross one another
and the triangles. How many ways are there to place the three points?

Counting the constants says that there are finitely many, and algebra that there are never more than twelve, six for each way up of the triangle.
Here every one of them is real. This is what a planar parallel robot, a plate on three legs, has to choose among when it is switched on.
