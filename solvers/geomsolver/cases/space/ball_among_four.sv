unit mm
use std
use std.sets

param r: Length hint(6)

a0 := point
a1 := point
v0 := point
v1 := point
c := point
fix((44, -20, 28)) a0
fix((44, 50, 28)) a1
fix((-15, 15, 40)) v0
fix((-15, 15, 0)) v1
fix((20, 55, 22)) c

O := point hint((22, 10, 18))
coin := circle(center: O, normal: std.z) hint(r: 6)
radius(r) coin
// the plane
std.origin distance(r, along: std.z) O
// the cylinder
axle := line(a0, a1)
O distance(20mm + r) axle
// the cone
spine := line(v0, v1)
cone := std.sets.Cone(spine, half: atan2(30, 40))
M := point hint((7, 14, 18))
M in boundary(cone)
ball := std.sets.Ball(O, r: r)
M in boundary(ball)
boundary(cone) tangent(at: M) boundary(ball)
// the ring, about the circle through its middle
core := circle(center: c, normal: std.z) hint(r: 31)
radius(31) core
m := point hint((20, 24, 22))
m coincident core
n := point hint((30, 24, 22))
along := line(m, n)
length(10) along
core tangent(at: m) along
across := line(m, O)
along perpendicular across
length(5mm + r) across
