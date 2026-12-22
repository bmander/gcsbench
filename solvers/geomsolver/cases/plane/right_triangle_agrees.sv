unit mm
use std

in std.front {
  A := point
  B := point hint((2.8, 0))
  C := point hint((3.1, 3.7))
  fix((0, 0)) A
  AB := line(A, B)
  BC := line(B, C)
  horizontal AB
  length(3) AB
  length(4) BC
  A distance(5) C
  AB perpendicular BC
}
