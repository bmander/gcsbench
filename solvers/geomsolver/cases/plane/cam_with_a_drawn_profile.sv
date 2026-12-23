unit mm
use std

theta := 0

in std.front {
  k0 := point
  k1 := point
  k2 := point
  k3 := point
  k4 := point
  k5 := point
  k6 := point
  k7 := point
  fix((40, 0)) k0
  fix((40, 16)) k1
  fix((24, 36)) k2
  fix((-10, 38)) k3
  fix((-34, 14)) k4
  fix((-28, -20)) k5
  fix((4, -36)) k6
  fix((40, -16)) k7
  cam := spline(k0, k1, k2, k3, k4, k5, k6, k7, k0) knots [0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 6, 6, 6] weights [1, 1, 1, 1.5, 1, 1, 0.5, 1, 1]

  T := point hint((40, 0))
  F := point hint((48, 0))
  arm := line(std.origin, F)
  east := point
  fix((60, 0)) east
  line(std.origin, east) angle(theta * 180 / pi) arm
  roller := circle(center: F) hint(r: 8)
  radius(8) roller
  T coincident cam
  T coincident roller
  touch := line(T, hint((40, 10)))
  length(10) touch
  cam tangent(at: T) touch
  touch tangent(at: p1) roller
}
