+++
title = "Theo Jansen's walking leg"
task = "move"
tags = ["linkage", "distance", "angle"]
sends = ["t"]
size = 120
frames = 36
exact = "each joint the apex of a triangle on the two before it"
holds = [
  "O = [0, 0]",
  "B = [-38, -7.8]",
  "A = [15*cos(t), 15*sin(t)]",
  "dist(B, C) = 41.5",
  "dist(A, C) = 50",
  "dist(A, D) = 61.9",
  "dist(B, D) = 39.3",
  "dist(B, E) = 40.1",
  "dist(C, E) = 55.8",
  "dist(D, F) = 36.7",
  "dist(E, F) = 39.4",
  "dist(D, G) = 49",
  "dist(F, G) = 65.7",
]

[let]
t = "2*pi*s"

[answer]
O = [0, 0]
B = [-38, -7.8]
A = ["15*cos(t)", "15*sin(t)"]
C = "apex(B, A, 41.5, 50)"
D = "apex(A, B, 61.9, 39.3)"
E = "apex(B, C, 40.1, 55.8)"
F = "apex(D, E, 36.7, 39.4)"
G = "apex(D, F, 49, 65.7)"

[draw]
lines = [["O", "A"], ["B", "C"], ["A", "C"], ["A", "D"], ["B", "D"], ["B", "E"], ["C", "E"], ["D", "F"], ["E", "F"], ["D", "G"], ["F", "G"]]
trace = ["G"]
+++

One leg of Theo Jansen's beach animals: eleven rods, one of them a crank, whose foot walks.

The crank $OA$ turns about $O = (0, 0)$ and is 15 long. $B = (-38, -7.8)$ is held as well. The rods are
$BC = 41.5$ and $AC = 50$, with $C$ above $AB$; $AD = 61.9$ and $BD = 39.3$, with $D$ below it;
$BE = 40.1$ and $CE = 55.8$, with $E$ to the left of $BC$; $DF = 36.7$ and $EF = 39.4$, with $F$ on the far
side of $DE$ from $B$; and $DG = 49$ and $FG = 65.7$, with the foot $G$ below $DF$.

The crank stands at the angle $t$ from the x axis, in radians, anticlockwise, and $t$ runs from 0 to
$2\pi$. No triangle turns over on the way.
