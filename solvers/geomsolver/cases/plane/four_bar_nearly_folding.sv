unit mm
use std

param t: Angle over (0deg, 360deg)

in std.front {
  A := point
  D := point
  B := point hint((10, 0))
  C := point hint((44.3373, 14.4117))
  fix((0, 0)) A
  fix((40, 0)) D
  ground := line(A, D)
  crank := line(A, B)
  ground angle(t) crank
  length(10) crank
  B distance(35) C
  D distance(15.005) C
}
