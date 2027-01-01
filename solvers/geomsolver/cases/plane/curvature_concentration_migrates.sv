unit mm
use std

a_len := 10

in std.front {
  J := point
  K := point
  c := point
  d := point
  fix((0, 0)) J
  fix((40, 40)) K
  // curvature circles: radius 3a/2 at J, 3(40 - a)/2 at K, centres on the
  // normals there, so the end curvatures are 2/(3a) and 2/(3(40 - a))
  jc := line(J, c)
  vertical jc
  length(1.5 * a_len) jc
  kd := line(K, d)
  horizontal kd
  length(1.5 * (40 - a_len)) kd
  before := circle(center: c) hint(r: 15)
  after := circle(center: d) hint(r: 45)
  radius(1.5 * a_len) before
  radius(1.5 * (40 - a_len)) after

  A := point hint((10, 0))
  B := point hint((40, 10))
  closure := spline(J, A, B, K)
  closure curvature(t == 0) before
  closure curvature(t == 1) after
}
