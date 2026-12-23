unit mm
use std

in std.front {
  A := point
  B := point
  C := point hint((6, 0))
  fix((0, 0)) A
  fix((10, 0)) B
  A distance(6) C
  C distance(4) B
}
