unit mm
use std

w := 10

in std.front {
  A := point
  B := point hint((10, 0))
  C := point hint((5, 8.660254))
  D := point hint((15, 8.660254))
  E := point hint((20, 0))
  fix((0, 0)) A
  AB := line(A, B)
  horizontal AB
  A distance(w) B
  A distance(10) C
  B distance(10) C
  C distance(10) D
  B distance(10) D
  D distance(10) E
  B distance(10) E
}
