unit mm
use std

mx := 65.05191910421242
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
channel := trace(Channel(o, xl, yl, zl).p over (u in (0, 1), v in (0, 1)))


A := point hint((32.53, -6.59, 11.875))
B := point hint((32.53, 6.59, 11.875))
A2 := point hint((34.08, -6.91, 21.75))
B2 := point hint((34.08, 6.91, 21.75))
A coincident channel
B coincident channel
o distance(11.875, along: zl) A
o distance(11.875, along: zl) B
// The two feet lie on a fixed ring. Their prescribed midpoint fixes their chord.
ab := line(A, B)
M := point hint((32.53, 0, 11.875))
M midpoint ab
o distance(mx / 2, along: xl) M
o distance(my / 2, along: yl) M

// The ruling is in the meridian plane through its foot and the axis.
a_base := point hint((32.53, -6.59, 0))
b_base := point hint((32.53, 6.59, 0))
a_plumb := line(A, a_base)
a_plumb parallel zl
o distance(0, along: zl) a_base
b_plumb := line(B, b_base)
b_plumb parallel zl
o distance(0, along: zl) b_base
a_radius := line(o, a_base)
b_radius := line(o, b_base)
a_meridian := plane(u: a_radius, v: zl)
b_meridian := plane(u: b_radius, v: zl)
fix(origin == (0, 0, 0)) a_meridian
fix(origin == (0, 0, 0)) b_meridian
A2 coincident a_meridian
B2 coincident b_meridian

aa := line(A, A2)
length(10) aa
channel tangent(at: A) aa
bb := line(B, B2)
length(10) bb
channel tangent(at: B) bb
