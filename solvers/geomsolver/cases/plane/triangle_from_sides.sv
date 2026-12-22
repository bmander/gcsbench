unit mm
use std

in std.front {
  A := point
  B := point hint((10, 0))
  C := point hint((3, 8))
  fix((0, 0)) A
  AB := line(A, B)
  horizontal AB
  A distance(14) B
  A distance(13) C
  B distance(15) C
}
