unit mm
use std

// The surface written out, quadratic both ways.
component Ground(o: point, x: line, y: line, z: line, u: Scalar, v: Scalar) {
  a0 := (1 - u)^2
  a1 := 2 * u * (1 - u)
  a2 := u^2
  b0 := (1 - v)^2
  b1 := 2 * v * (1 - v)
  b2 := v^2
  p := point hint((96 * u, 96 * v, 10))
  o distance(96 * u, along: x) p
  o distance(96 * v, along: y) p
  o distance(a0 * (8 * b0 + 24 * b1) + a1 * (-16 * b1 + 32 * b2) + a2 * (16 * b0 + 40 * b1 + 8 * b2), along: z) p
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
ground := trace(Ground(o, xl, yl, zl).p over (u in (0, 1), v in (0, 1)))

component Stool() {
  a := point hint((14.7, -44.832, -39.424))
  b := point hint((-9.355, 0.3408, -55.9744))
  c := point hint((35.185, 5.5824, -38.0032))
  std.origin distance(14.7, along: std.x) a
  std.origin distance(-44.832, along: std.y) a
  std.origin distance(-39.424, along: std.z) a
  std.origin distance(-9.355, along: std.x) b
  std.origin distance(0.3408, along: std.y) b
  std.origin distance(-55.9744, along: std.z) b
  std.origin distance(35.185, along: std.x) c
  std.origin distance(5.5824, along: std.y) c
  std.origin distance(-38.0032, along: std.z) c
}
stool := Stool()
std.origin distance(48, along: std.x) stool.std.origin
std.origin distance(56, along: std.y) stool.std.origin
stool.std.x perpendicular std.y
P := point hint((62.7, 11.168, 26.576))
Q := point hint((38.645, 56.3408, 10.0256))
R := point hint((83.185, 61.5824, 27.9968))
P coincident stool.a
Q coincident stool.b
R coincident stool.c
P coincident ground
Q coincident ground
R coincident ground
