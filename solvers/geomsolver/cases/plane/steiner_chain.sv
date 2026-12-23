unit mm
use std

param t: Angle over (0deg, 360deg)

in std.front {
  O := point
  Q := point
  fix((0, 0)) O
  fix((14, 0)) Q
  inner := circle(center: O) hint(r: 10)
  outer := circle(center: Q) hint(r: 36)
  radius(10) inner
  radius(36) outer
  cycle 6 as i {
    C := point
    c := circle(center: C)
    c tangent(external: true) inner
    c tangent(external: false) outer
    c tangent(external: true) next.c
  }
  ground := line(O, Q)
  arm := line(O, C[0])
  ground angle(t) arm
}
