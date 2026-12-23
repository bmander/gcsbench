+++
title = "Jessen's icosahedron, which gives and does not move"
task = "diagnose"
tags = ["distance", "near-singular", "second order"]
size = 50
exact = "thirty distances between twelve points, of rank 29, that hold the shape all the same"

[diagnosis]
freedoms = 6
conflict = false

[start]
A = [20, 10, 0]
B = [20, -10, 0]
C = [-20, 10, 0]
D = [-20, -10, 0]
E = [0, 20, 10]
F = [0, 20, -10]
G = [0, -20, 10]
H = [0, -20, -10]
I = [10, 0, 20]
J = [-10, 0, 20]
K = [10, 0, -20]
L = [-10, 0, -20]

[draw]
lines = [["A", "C"], ["B", "D"], ["E", "G"], ["F", "H"], ["I", "K"], ["J", "L"], ["A", "E"], ["A", "F"], ["A", "I"], ["A", "K"], ["B", "G"], ["B", "H"], ["B", "I"], ["B", "K"], ["C", "E"], ["C", "F"], ["C", "J"], ["C", "L"], ["D", "G"], ["D", "H"], ["D", "J"], ["D", "L"], ["E", "I"], ["E", "J"], ["F", "K"], ["F", "L"], ["G", "I"], ["G", "J"], ["H", "K"], ["H", "L"]]
+++

Twelve points in space and thirty distances between them, with nothing held in place. The points stand at

| | | | |
|---|---|---|---|
| $A = (20, 10, 0)$ | $B = (20, -10, 0)$ | $C = (-20, 10, 0)$ | $D = (-20, -10, 0)$ |
| $E = (0, 20, 10)$ | $F = (0, 20, -10)$ | $G = (0, -20, 10)$ | $H = (0, -20, -10)$ |
| $I = (10, 0, 20)$ | $J = (-10, 0, 20)$ | $K = (10, 0, -20)$ | $L = (-10, 0, -20)$ |

Six of the distances are 40: $AC$, $BD$, $EG$, $FH$, $IK$ and $JL$. The other twenty-four are $10\sqrt6$: each of $A$, $B$, $C$ and $D$ to each of the two
nearest among $E$ to $H$ and the two nearest among $I$ to $L$, and each of $E$ to $H$ to the two nearest among $I$ to $L$.

They are the edges of a polyhedron with twenty triangular faces, which Børge Jessen described in 1967. How many ways are there for the points to move?

As a rigid body, six ways, and no others: the shape is held. To first order there is a seventh, for the thirty equations have only the rank of
29 where the points stand, and a model of it in card can be felt to give. But that motion changes the distances to second order, and
does not go on. A count by rank says seven. None of the distances conflict.
