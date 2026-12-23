unit mm
use std

A0 := point
A1 := point
A2 := point
B0 := point
B1 := point
B2 := point
fix((30, 0, 0)) A0
fix((-15, 15 * sqrt(3), 0)) A1
fix((-15, -15 * sqrt(3), 0)) A2
B0 distance(30 * sqrt(3)) B1
B1 distance(30 * sqrt(3)) B2
B2 distance(30 * sqrt(3)) B0
A0 distance(50) B2
A1 distance(50) B0
A2 distance(50) B1
strut := sqrt(2500 + 1800 * sqrt(3))
A0 distance(strut) B0
A1 distance(strut) B1
A2 distance(strut) B2
