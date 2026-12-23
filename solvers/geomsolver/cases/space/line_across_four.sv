unit mm
use std

A := point
B := point
C := point
D := point
E := point
F := point
G := point
H := point
P := point
Q := point
R := point
S := point
fix((-16, -3, -3)) A
fix((4, -3, -3)) B
fix((-2, -11, 1)) C
fix((-2, 9, 1)) D
fix((2, 1, -5)) E
fix((2, 1, 15)) F
fix((2, 16, 5)) G
fix((14, -8, 17)) H
P coincident line(A, B)
Q coincident line(C, D)
R coincident line(E, F)
S coincident line(G, H)
across := line(P, Q)
R coincident across
S coincident across
