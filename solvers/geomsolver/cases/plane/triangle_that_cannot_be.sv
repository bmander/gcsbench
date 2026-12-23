unit mm
use std

in std.front {
  A := point
  B := point hint((100, 0))
  C := point hint((41, 6))
  fix((0, 0)) A
  AB := line(A, B)
  horizontal AB
  length(100) AB
  B distance(59) C
  C distance(40) A
}
