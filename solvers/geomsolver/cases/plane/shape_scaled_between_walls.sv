unit mm
use std

param d: Length over (80, 96)

in std.front {
  // the shape as it was drawn
  a := point
  b := point
  c := point
  e := point
  f := point
  fix((0, 0)) a
  fix((4, 1)) b
  fix((3, 4)) c
  fix((-1, 3)) f
  fix((2, 2)) e
  // and as it stands
  A := point
  B := point
  C := point
  C mapped(a -> A, b -> B) c
  D := point
  D mapped(a -> A, b -> B) f
  E := point
  E mapped(a -> A, b -> B) e
  left := point
  right := point
  fix((0, 90)) left
  fix((100, 70)) right
  A coincident std.x
  D coincident std.z
  C coincident line(left, right)
  std.origin distance(d, along: right) B
}
