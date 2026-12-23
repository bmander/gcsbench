unit mm
use std

l1 := 8.9443
l2 := 16.0312
l3 := 16.0312

A := point
B := point
C := point
P := point hint((6, 0, 8))
fix((10, 0, 0)) A
fix((-5, 5 * sqrt(3), 0)) B
fix((-5, -5 * sqrt(3), 0)) C
A distance(l1) P
B distance(l2) P
C distance(l3) P
