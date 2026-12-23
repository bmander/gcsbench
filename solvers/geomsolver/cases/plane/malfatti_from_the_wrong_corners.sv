unit mm
use std

in std.front {
  A := point
  B := point
  C := point
  fix((0, 0)) A
  fix((96, 0)) B
  fix((0, 72)) C
  AB := line(A, B)
  BC := line(B, C)
  CA := line(C, A)
  P := point hint((70, 10))
  Q := point hint((10, 50))
  R := point hint((10, 10))
  c1 := circle(center: P) hint(r: 8)
  c2 := circle(center: Q) hint(r: 8)
  c3 := circle(center: R) hint(r: 8)
  AB tangent(side: left) c1
  CA tangent(side: left) c1
  AB tangent(side: left) c2
  BC tangent(side: left) c2
  BC tangent(side: left) c3
  CA tangent(side: left) c3
  c1 tangent(external: true) c2
  c2 tangent(external: true) c3
  c3 tangent(external: true) c1
  // inside the third side too
  P distance(>= 0, side: left) BC
  Q distance(>= 0, side: left) CA
  R distance(>= 0, side: left) AB
}
