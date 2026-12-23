unit mm
use std

length := 65.49149906069117

in std.front {
  J := point
  K := point
  fix((0, 0)) J
  fix((60, 0)) K
  A := point hint((10, -12))
  B := point hint((50, -12))
  J distance(10, along: right) A
  J distance(50, along: right) B
  A level(up) B
  cable := spline(J, A, B, K) weights [1, 2, 2, 1]
  length(length) cable
}
