// a spline here is a cubic, so each quadratic is raised to one: the same curve, its inner poles two thirds of the way
// to the quadratic's
unit mm
use std

param a: Angle hint(0)

component Arm() {
  m0 := point hint((0, 0, 29))
  m1 := point hint((44.8, -16.9, 25))
  m2 := point hint((74.1, -38.9, 18.3))
  m3 := point hint((88, -66, 9))
  std.origin distance(0, along: std.x) m0
  std.origin distance(0, along: std.y) m0
  std.origin distance(29, along: std.z) m0
  std.origin distance(2 * 67.2 / 3, along: std.x) m1
  std.origin distance(-2 * 25.4 / 3, along: std.y) m1
  std.origin distance((29 + 2 * 23) / 3, along: std.z) m1
  std.origin distance((88 + 2 * 67.2) / 3, along: std.x) m2
  std.origin distance((-66 - 2 * 25.4) / 3, along: std.y) m2
  std.origin distance((9 + 2 * 23) / 3, along: std.z) m2
  std.origin distance(88, along: std.x) m3
  std.origin distance(-66, along: std.y) m3
  std.origin distance(9, along: std.z) m3
  middle := spline(m0, m1, m2, m3)
}
arm := Arm()
arm.std.origin coincident std.origin
arm.std.z parallel(sense: same) std.z
std.x angle(a, about: std.z) arm.std.x

h0 := point
h1 := point
h2 := point
h3 := point
fix((75, -10, -40)) h0
fix(((75 + 2 * 65) / 3, (-10 + 2 * 10) / 3, (-40 + 2 * 20) / 3)) h1
fix(((35 + 2 * 65) / 3, (70 + 2 * 10) / 3, (40 + 2 * 20) / 3)) h2
fix((35, 70, 40)) h3
held := spline(h0, h1, h2, h3)

P := point
Q := point
P coincident held
Q coincident arm.middle
across := line(P, Q)
length(15) across
m1 := point hint((60, 30, 15))
m2 := point hint((70, -30, 21))
along1 := line(P, m1)
along2 := line(Q, m2)
length(10) along1
length(10) along2
held tangent(at: P) along1
arm.middle tangent(at: Q) along2
across perpendicular along1
across perpendicular along2
