unit mm
use std

in std.front {
  A := point
  B := point
  C := point
  D := point
  fix((0, 0)) A
  horizontal (line(A, B))
  A distance(10) B
  B distance(10) C
  C distance(10) D
  D distance(10) A
  A distance(14.14) C
  B distance(14.14) D
}
