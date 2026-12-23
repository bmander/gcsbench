unit mm
use std

A := point
B := point
C := point
D := point
fix((0, 0, 0)) A
fix((40, 0, 0)) B
fix((0, 0, 12)) C
fix((20, 20 * sqrt(3), 12)) D
P := point hint((0, 0, 0))
Q := point hint((10.97, 18.99, 12))
P coincident line(A, B)
Q coincident line(C, D)
P distance(25) Q
