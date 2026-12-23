unit mm
use std

param t: Angle over (0deg, 360deg)

in std.front {
  O := point
  B := point
  A := point hint((15, 0))
  C := point hint((-21.0, 30.1))
  D := point hint((-36.1, -47.1))
  E := point hint((-78, -5))
  F := point hint((-71, -44))
  G := point hint((-38, -96))
  fix((0, 0)) O
  fix((-38, -7.8)) B
  crank := line(O, A)
  datum := line(O, hint((10, 0)))
  length(10) datum
  horizontal datum
  datum angle(t) crank
  length(15) crank
  B distance(41.5) C
  A distance(50) C
  A distance(61.9) D
  B distance(39.3) D
  B distance(40.1) E
  C distance(55.8) E
  D distance(36.7) F
  E distance(39.4) F
  D distance(49) G
  F distance(65.7) G
}
