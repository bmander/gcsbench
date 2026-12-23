unit mm
use std

in std.front {
  A := point
  B := point
  C := point
  fix((0, 0)) A
  fix((84, 0)) B
  fix((30, 72)) C
  AB := line(A, B)
  BC := line(B, C)
  CA := line(C, A)
  P := point hint((36, 20))
  Q := point hint((44, 20))
  R := point hint((36, 30))
  c1 := circle(center: P) hint(r: 3)
  c2 := circle(center: Q) hint(r: 3)
  c3 := circle(center: R) hint(r: 3)
  AB tangent(side: left) c1
  CA tangent(side: left) c1
  AB tangent(side: left) c2
  BC tangent(side: left) c2
  BC tangent(side: left) c3
  CA tangent(side: left) c3
  c1 tangent(external: true) c2
  c2 tangent(external: true) c3
  c3 tangent(external: true) c1
}
