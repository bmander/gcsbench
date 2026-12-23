unit mm
use std

// an ellipse by its center and the ends of its axes
component Rim(c: point, a: point, b: point, u: Angle) {
  p := point(x: c.x + (a.x - c.x) * cos(u) + (b.x - c.x) * sin(u), y: c.y + (a.y - c.y) * cos(u) + (b.y - c.y) * sin(u))
}

in std.front {
  C := point hint((5, 0))
  A := point hint((50, 10))
  B := point hint((0, 25))
  c0 := point
  c1 := point
  c2 := point
  c3 := point
  c4 := point
  fix((4, -37)) c0
  fix((52, -1)) c1
  fix((70, 50)) c2
  fix((-20, 45)) c3
  fix((-50, -40)) c4
  s0 := line(c0, c1)
  s1 := line(c1, c2)
  s2 := line(c2, c3)
  s3 := line(c3, c4)
  s4 := line(c4, c0)
  long := line(C, A)
  short := line(C, B)
  long perpendicular(sense: ccw) short
  T0 := point hint((28, -19))
  T1 := point hint((61, 25))
  T2 := point hint((25, 47))
  T3 := point hint((-35, 3))
  T4 := point hint((-23, -38))
}
T0 coincident s0
T1 coincident s1
T2 coincident s2
T3 coincident s3
T4 coincident s4
rim := trace(Rim(C, A, B).p over u in (0deg, 360deg))
T0 coincident rim
T1 coincident rim
T2 coincident rim
T3 coincident rim
T4 coincident rim
rim tangent(at: T0) s0
rim tangent(at: T1) s1
rim tangent(at: T2) s2
rim tangent(at: T3) s3
rim tangent(at: T4) s4
