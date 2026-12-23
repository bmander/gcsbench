unit mm
use std

param s: Scalar hint(0.4)

in std.front {
  k0 := point
  k1 := point
  k2 := point
  k3 := point
  fix((0, 0)) k0
  fix((18, 17)) k1
  fix((38, 43)) k2
  fix((84, -36)) k3
  hill := spline(k0, k1, k2, k3) weights [1, 3, 3, 1]

  P := point hint((24, 21))
  O := point hint((27, 8))
  bend := circle(center: O) hint(r: 14.0625)
  radius(14.0625) bend
  P coincident(t == s) hill
  P coincident bend
  hill curvature(t == s) bend
}
