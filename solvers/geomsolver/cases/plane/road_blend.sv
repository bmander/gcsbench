unit mm
use std

in std.front {
  J := point
  K := point
  c := point
  d := point
  fix((0, 0)) J
  fix((65, 40)) K
  fix((0, 30)) c
  fix((2.5, 86.875)) d
  before := circle(center: c) hint(r: 30)
  after := circle(center: d) hint(r: 78.125)
  radius(30) before
  radius(78.125) after

  A := point hint((12, 3))
  B := point hint((42, 16))
  road := spline(J, A, B, K)
  road curvature(t == 0) before
  road curvature(t == 1) after
}
