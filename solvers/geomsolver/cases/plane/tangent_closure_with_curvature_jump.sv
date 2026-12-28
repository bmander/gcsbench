unit mm
use std

in std.front {
  J := point
  K := point
  c := point
  d := point
  fix((0, 0)) J
  fix((40, 20)) K
  fix((0, 60)) c
  fix((32.5, 20)) d
  before := circle(center: c) hint(r: 60)
  after := circle(center: d) hint(r: 7.5)
  radius(60) before
  radius(7.5) after

  A := point hint((14, 2))
  B := point hint((36, 8))
  closure := spline(J, A, B, K)
  closure curvature(t == 0) before
  closure curvature(t == 1) after
}
