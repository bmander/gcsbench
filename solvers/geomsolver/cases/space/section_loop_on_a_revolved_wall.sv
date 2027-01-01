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
  r := 30 * (1 - ma)^3 + 33.5 * m1.x + 34 * m1.y + 33.5 * m1.z + 30 * mb^3
  h := 10 * m1.x + 20 * m1.y + 30 * m1.z + 40 * mb^3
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

A := point hint((33.08, -6.71, 20))
B := point hint((33.08, 6.71, 20))
C := point hint((29.4, 5.96, 0))
D := point hint((29.4, -5.96, 0))
A coincident channel
B coincident channel
C coincident channel
D coincident channel
o distance(20, along: zl) A
o distance(20, along: zl) B
o distance(0, along: zl) C
o distance(0, along: zl) D
ab := line(A, B)
length(13.410179828666632) ab
dc := line(D, C)
length(11.920159847703673) dc
ad := line(A, D)
length(20.348525745124633) ad
bc := line(B, C)
length(20.348525745124633) bc
// twice the midpoint of AB, driven round: A and B symmetric about it in plan
M := point hint((33.08, 0, 20))
o distance(mx / 2, along: xl) M
o distance(my / 2, along: yl) M
o distance(20, along: zl) M
am := line(A, M)
bm := line(B, M)
length(6.705089914333316) am
length(6.705089914333316) bm
