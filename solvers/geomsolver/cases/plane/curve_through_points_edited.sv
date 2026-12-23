unit mm
use std

qx := 60
qy := 18

in std.front {
  P0 := point
  P1 := point
  P2 := point
  P3 := point
  P4 := point
  P5 := point
  P6 := point
  fix((0, 0)) P0
  fix((8, 16)) P1
  fix((112, 20)) P5
  fix((120, 4)) P6
  road := spline(P0, P1, P2, P3, P4, P5, P6) knots [0, 0, 0, 0, 1, 2, 3, 4, 4, 4, 4]
  g := point
  Q := point
  h := point
  fix((26, 33)) g
  fix((qx, qy)) Q
  fix((94, 27)) h
  g coincident(t == 1) road
  Q coincident(t == 2) road
  h coincident(t == 3) road
}
