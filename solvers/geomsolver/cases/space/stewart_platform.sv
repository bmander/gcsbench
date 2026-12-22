unit mm
use std

l1 := 13.0767
l2 := 13.0767
l3 := 13.0767
l4 := 13.0767
l5 := 13.0767
l6 := 13.0767

side := 6 * sqrt(3)

A := point
B := point
C := point
fix((10, 0, 0)) A
fix((-5, 5 * sqrt(3), 0)) B
fix((-5, -5 * sqrt(3), 0)) C
P := point hint((3, 5.196152, 9))
Q := point hint((-6, 0, 9))
R := point hint((3, -5.196152, 9))
P distance(side) Q
Q distance(side) R
R distance(side) P
A distance(l1) P
B distance(l2) P
B distance(l3) Q
C distance(l4) Q
C distance(l5) R
A distance(l6) R
