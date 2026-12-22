unit mm
use std

A := point
B := point hint((7, 0, 0))
C := point hint((1, 5, 0))
P := point hint((3, 2, 4))
fix((0, 0, 0)) A
B coincident std.x
C coincident std.top
A distance(8) B
A distance(6) C
B distance(10) C
A distance(7) P
B distance(9) P
C distance(7) P
