// The water's area is (OR + AL) times how far L is from the wall, over 2: with `m` as far up the wall as OR and AL
// together, and `n` across from it as far as L, the area is 1200 where Om is to OA as 60 is to On.
unit mm
use std

t := 0
param l: Length hint(30)

in std.front {
  O := point
  A := point hint((-40, 0))
  C := point hint((0, 110))
  D := point hint((-40, 110))
  fix((0, 0)) O
  bottom := line(O, A)
  upright := line(O, C)
  away := line(A, D)
  length(40) bottom
  length(110) upright
  length(110) away
  upright perpendicular bottom
  away parallel(sense: same) upright
  back := point
  fix((-10, 0)) back
  line(O, back) angle(-t * 180deg / pi) bottom
  R := point hint((0, 30))
  R coincident upright
  // from the far wall's foot to its top and to the bottom's other end: one curve, in thirds of its two sides
  repeat 2 as k {
    rise := point hint((-40, 36.7 * k + 36.7))
    run := point hint((-13.3 - 13.3 * k, 0))
    rise coincident away
    A distance(110 * (k + 1) / 3) rise
    run coincident bottom
    O distance(40 * (k + 1) / 3) run
  }
  outline := spline(O, run[0], run[1], A, rise[0], rise[1], D) knots [0, 0, 0, 0, 1, 1, 1, 2, 2, 2, 2]
  L := point hint((-40, 30))
  L coincident outline
  R level(up) L
  m := point hint((0, 60))
  m coincident upright
  L distance(l) bottom
  over := point hint((-40, 30))
  across := line(R, over)
  across parallel(sense: same) bottom
  length(40) across
  m distance(l) across
  n := point hint((-40, 0))
  n coincident bottom
  n level(bottom) L
  v := point hint((0, 60))
  v coincident upright
  O distance(60) v
  line(A, m) parallel(sense: same) (line(n, v))
}
