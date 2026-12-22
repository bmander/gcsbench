unit mm
use std

in std.front {
  A := point
  D := point
  B := point hint((10, 0))
  C := point hint((43.3333, 24.7767))
  fix((0, 0)) A
  fix((40, 0)) D
  A distance(10) B
  B distance(35) C
  D distance(25) C
}
