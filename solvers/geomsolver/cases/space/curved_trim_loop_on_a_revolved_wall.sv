unit mm
use std

mx := 66.1544940042838
my := 0

// The channel wall written out: the generatrix is the cubic B-spline with poles (30, 0),
// (33.5, 10), (34, 20), (33.5, 30), (30, 40) in (radius, z) on clamped uniform knots, taken
// round the z axis. `m1` has for its coordinates the second, third and fourth blending
// functions along u, as in ball_over_hills.
component Channel(o: point, x: line, y: line, z: line, u: Scalar, v: Scalar) {
  ma := min(2 * u, 1)
  mb := max(2 * u - 1, 0)
  m1 := point hint((0.25, 0.5, 0.25))
  o distance((3 * ma * (1 - ma)^2 + 1.5 * ma^2 * (1 - ma) + ma^3 / 4) * (1 - mb)^3, along: x) m1
  o distance(1.5 * ma^2 * (1 - ma) + ma^3 * ((1 - mb)^3 / 2 + 1.5 * mb * (1 - mb)^2), along: y) m1
  o distance(ma^3 * ((1 - mb)^3 / 4 + 1.5 * mb * (1 - mb)^2 + 3 * mb^2 * (1 - mb)), along: z) m1
  r := 30mm * (1 - ma)^3 + 33.5 * m1.x + 34 * m1.y + 33.5 * m1.z + 30mm * mb^3
  h := 10 * m1.x + 20 * m1.y + 30 * m1.z + 40mm * mb^3
  p := point hint((33.75, 0, 20))
  o distance(r * cos(v * 360deg), along: x) p
  o distance(r * sin(v * 360deg), along: y) p
  o distance(h, along: z) p
}

o := point
fix((0, 0, 0)) o
ex := point
ey := point
ez := point
fix((1, 0, 0)) ex
fix((0, 1, 0)) ey
fix((0, 0, 1)) ez
xl := line(o, ex)
yl := line(o, ey)
zl := line(o, ez)
channel := trace(Channel(o, xl, yl, zl).p over (u in (0, 1), v in (-0.25, 1.25)))

A := point hint((33.08, -6.71, 20))
B := point hint((33.08, 6.71, 20))
A coincident channel
B coincident channel
o distance(20, along: zl) A
o distance(20, along: zl) B
ab := line(A, B)
M := point hint((33.08, 0, 20))
M midpoint ab
o distance(mx/2, along: xl) M
o distance(my/2, along: yl) M

// The solved upper corners locate their meridian planes.
left_foot := point hint((33.08, -6.71, 0))
right_foot := point hint((33.08, 6.71, 0))
line(A, left_foot) parallel zl
line(B, right_foot) parallel zl
o distance(0, along: zl) left_foot
o distance(0, along: zl) right_foot
left_ray := line(o, left_foot)
right_ray := line(o, right_foot)
left_meridian := plane(u: left_ray, v: zl)
right_meridian := plane(u: right_ray, v: zl)
fix(origin == (0, 0, 0)) left_meridian
fix(origin == (0, 0, 0)) right_meridian

C := point hint((29.4, 5.96, 0))
C coincident right_meridian
o distance(30, along: right_ray) C
o distance(0, along: zl) C

D := point hint((29.4, -5.96, 0))
D coincident left_meridian
o distance(30, along: left_ray) D
o distance(0, along: zl) D

R1 := point hint((32.83, 6.66, 10))
R1 coincident right_meridian
o distance(33.5, along: right_ray) R1
o distance(10, along: zl) R1

R2 := point hint((33.08, 6.71, 15))
R2 coincident right_meridian
o distance(33.75, along: right_ray) R2
o distance(15, along: zl) R2

L1 := point hint((32.83, -6.66, 10))
L1 coincident left_meridian
o distance(33.5, along: left_ray) L1
o distance(10, along: zl) L1

L2 := point hint((33.08, -6.71, 15))
L2 coincident left_meridian
o distance(33.75, along: left_ray) L2
o distance(15, along: zl) L2

// The circular arcs' middle poles are on the driven bisector.
Mtop := point hint((34.44, 0, 20))
o distance(mx / (2*cos(0.2rad)^2), along: xl) Mtop
o distance(my / (2*cos(0.2rad)^2), along: yl) Mtop
o distance(20, along: zl) Mtop
Mbase := point hint((30.61, 0, 0))
o distance(30 * mx / (2*33.75*cos(0.2rad)^2), along: xl) Mbase
o distance(30 * my / (2*33.75*cos(0.2rad)^2), along: yl) Mbase
o distance(0, along: zl) Mbase
