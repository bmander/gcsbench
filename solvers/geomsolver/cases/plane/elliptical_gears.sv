unit mm
use std

param t: Angle over (-150deg, 150deg)
// how far the point of contact is from the first shaft
param r: Length hint(20)

in std.front {
  O1 := point
  O2 := point
  F1 := point
  F2 := point
  T := point
  fix((0, 0)) O1
  fix((100, 0)) O2
  shafts := line(O1, O2)
  first := line(O1, F1)
  shafts angle(t) first
  length(60) first
  T coincident shafts
  O1 distance(r) T
  F1 distance(100mm - r) T
  // where the ellipses touch, each is the other's mirror image: the way from focus to focus is straight,
  // and the second's is as far from there as the first's shaft
  T coincident line(F1, F2)
  T distance(r) F2
  claim O2 distance(60) F2
}
