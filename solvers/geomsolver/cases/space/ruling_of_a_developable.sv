unit mm
use std

param d: Length over (36, 84)

a0 := point
a1 := point
a2 := point
a3 := point
fix((30, 0, 0)) a0
fix((50, 20, 0)) a1
fix((70, 60, 20)) a2
fix((90, 120, 100)) a3
low := spline(a0, a1, a2, a3)
b0 := point
b1 := point
b2 := point
b3 := point
fix((72, 0, 0)) b0
fix((92, 48, 0)) b1
fix((112, 116, 48)) b2
fix((132, 204, 184)) b3
high := spline(b0, b1, b2, b3) weights [1, 2, 4, 8]

P := point hint((36, 6.6, 0.64))
Q := point hint((78, 15, 1.48))
P coincident low
Q coincident high
std.origin distance(d, along: std.x) P
// one direction is square to both edges and to the ruling: the normal of the sheet's plane there
p1 := point hint((41, 15, 3))
q1 := point hint((82, 24, 4))
p := line(P, p1)
q := line(Q, q1)
length(10) p
length(10) q
low tangent(at: P) p
high tangent(at: Q) q
n := axis
n coincident P
n perpendicular p
n perpendicular q
n perpendicular line(P, Q)
