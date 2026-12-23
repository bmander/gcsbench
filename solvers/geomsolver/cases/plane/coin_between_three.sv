unit mm
use std

in std.front {
  A := point
  B := point
  C := point
  P := point hint((45, 45))
  fix((0, 0)) A
  fix((69, 0)) B
  fix((0, 92)) C
  a := circle(center: A) hint(r: 23)
  b := circle(center: B) hint(r: 46)
  c := circle(center: C) hint(r: 69)
  radius(23) a
  radius(46) b
  radius(69) c
  coin := circle(center: P) hint(r: 25)
  coin tangent(external: true) a
  coin tangent(external: true) b
  coin tangent(external: true) c
}
