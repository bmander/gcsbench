// As the ladder slides it turns about the point straight in from both its ends; it is shortest where the way there
// from the corner is square to it.
unit mm
use std

in std.front {
  A := point
  B := point
  A coincident std.x
  B coincident std.z
  K := point
  fix((27, 64)) K
  ladder := line(A, B)
  K coincident ladder
  center := point hint((50, 140))
  A level(right) center
  B level(up) center
  line(K, center) perpendicular ladder
}
