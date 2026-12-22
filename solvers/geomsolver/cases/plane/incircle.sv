unit mm
use std

in std.front {
  A := point
  B := point
  C := point
  fix((0, 0)) A
  fix((14, 0)) B
  fix((5, 12)) C
  AB := line(A, B)
  BC := line(B, C)
  CA := line(C, A)
  I := point hint((8, 3))
  incircle := circle(center: I) hint(r: 1)
  AB tangent(side: left) incircle
  BC tangent(side: left) incircle
  CA tangent(side: left) incircle
}
