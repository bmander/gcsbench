unit mm
use std

in std.front {
  a0 := point
  a1 := point
  a2 := point
  a3 := point
  fix((0, 0)) a0
  fix((26, 35)) a1
  fix((55, 47)) a2
  fix((81, 13)) a3
  low := spline(a0, a1, a2, a3) weights [1, 3, 3, 1]
  b0 := point
  b1 := point
  b2 := point
  b3 := point
  fix((-4.2, 25.35)) b0
  fix((23.8, 72.35)) b1
  fix((56.8, 61.35)) b2
  fix((88.8, 2.35)) b3
  high := spline(b0, b1, b2, b3) weights [1, 3, 3, 1]

  O := point hint((45, 46))
  P := point hint((50, 36))
  Q := point hint((48, 57))
  coin := circle(center: O) hint(r: 12.5)
  radius(12.5) coin
  P coincident low
  Q coincident high
  P coincident coin
  Q coincident coin
  p := line(P, hint((60, 38)))
  q := line(Q, hint((60, 57)))
  low tangent(at: P) p
  high tangent(at: Q) q
  p tangent(at: p1) coin
  q tangent(at: p1) coin
}
