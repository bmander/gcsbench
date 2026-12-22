unit mm
use std

A := point
B := point
C := point
D := point
fix((-5, 0, 0)) A
fix((10, 0, 0)) B
fix((-1, -5, 10)) C
fix((7, 11, -2)) D
AB := line(A, B)
CD := line(C, D)
P := point hint((0, 1, 0))
Q := point hint((5, 5, 3))
P coincident AB
Q coincident CD
PQ := line(P, Q)
PQ perpendicular AB
PQ perpendicular CD
