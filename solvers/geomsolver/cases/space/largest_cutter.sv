unit mm
use std

component Hollow(o: point, x: line, y: line, z: line, u: Scalar, v: Scalar) {
  a0 := (1 - u)^2
  a1 := 2 * u * (1 - u)
  a2 := u^2
  b0 := (1 - v)^2
  b1 := 2 * v * (1 - v)
  b2 := v^2
  p := point hint((80 * u, 60 * v, 10))
  o distance(80 * u, along: x) p
  o distance(60 * v, along: y) p
  o distance(a0 * (-38.38 * b0 + 38.3 * b1 + 43.7 * b2) + a1 * (-25.5 * b0 + -29.46 * b1 + 10.5 * b2) + a2 * (101.3 * b0 + 16.7 * b1 + 91.22 * b2), along: z) p
}

o := point
fix((0, 0, 0)) o
ex := point
ey := point
ez := point
fix((1, 0, 0)) ex
fix((0, 1, 0)) ey
fix((0, 0, 1)) ez
xl := line(o, ex)
yl := line(o, ey)
zl := line(o, ez)
hollow := trace(Hollow(o, xl, yl, zl).p over (u in (0, 1), v in (0, 1)))

T := point hint((30, 30, 12))
O := point hint((28, 26, 36))
T coincident hollow
o distance(30, along: yl) T
up := line(T, O)
length(25) up
hollow perpendicular(at: T) up

// the way the hollow bends most: 25 there, and as much on the one side of it by 45° as on the other
most := plane(u: hint(dir: (1, 0, 0.1)), v: up)
one_side := plane(u: hint(dir: (1, 1, 0.2)), v: up)
other_side := plane(u: hint(dir: (1, -1, 0)), v: up)
most.origin coincident T
one_side.origin coincident T
other_side.origin coincident T
most.u perpendicular up
most.u angle(45, about: up) one_side.u
most.u angle(-45, about: up) other_side.u
in most {
  c := point hint((0, 25))
  tightest := circle(center: c) hint(r: 25)
  most.origin distance(0, along: right) c
  radius(25) tightest
}
in one_side {
  l := point hint((0, 40))
  one := circle(center: l) hint(r: 40)
  one_side.origin distance(0, along: right) l
}
in other_side {
  r := point hint((0, 40))
  other := circle(center: r) hint(r: 40)
  other_side.origin distance(0, along: right) r
}
hollow curvature(at: T) tightest
hollow curvature(at: T) one
hollow curvature(at: T) other
one equal other
