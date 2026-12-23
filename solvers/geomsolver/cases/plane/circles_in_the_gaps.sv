unit mm
use std

in std.front {
  l := point
  r := point
  fix((-30, 0)) l
  fix((30, 0)) r
  around := circle(center: std.origin) hint(r: 60)
  left := circle(center: l) hint(r: 30)
  right := circle(center: r) hint(r: 30)
  radius(60) around
  radius(30) left
  radius(30) right
  repeat 8 as i {
    P := point
    coin := circle(center: P) hint(r: 1)
  }
  coin[0] tangent(external: false) around
  coin[0] tangent(external: true) left
  coin[0] tangent(external: true) right
  coin[1] tangent(external: true) left
  coin[1] tangent(external: true) right
  coin[2] tangent(external: true) right
  repeat 7 as i {
    coin[i] tangent(external: true) coin[i + 1]
  }
  repeat 6 as i {
    coin[i] tangent(external: true) coin[i + 2]
  }
  repeat 5 as i {
    coin[i] tangent(external: true) coin[i + 3]
  }
}
