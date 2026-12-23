// Each part is an instance standing in a frame of its own, with its far hinge drawn on it: a point,
// and a line along the axis.
unit mm
use std

// in radians
t := 0

component Odd() {
  in std.top {
    far := point
    fix((10, 0)) far
    away := point
    fix((10, -10)) away
    way := line(far, away)
  }
}
component Even() {
  in std.top {
    far := point
    fix((10, 0)) far
    away := point
    fix((10, 10)) away
    way := line(far, away)
  }
}
link1 := Odd()
link2 := Even()
link3 := Odd()
link4 := Even()
link5 := Odd()
link6 := Even()

// the first on the ground
link1.std.origin coincident std.origin
link1.std.z parallel(sense: same) std.z
link1.std.x parallel(sense: same) std.x
// round the ring, the first hinge driven
link2.std.origin coincident link1.far
link2.std.z parallel(sense: same) link1.way
link1.std.x angle(t * 180deg / pi, about: link2.std.z) link2.std.x
link3.std.origin coincident link2.far
link3.std.z parallel(sense: same) link2.way
link4.std.origin coincident link3.far
link4.std.z parallel(sense: same) link3.way
link5.std.origin coincident link4.far
link5.std.z parallel(sense: same) link4.way
link6.std.origin coincident link5.far
link6.std.z parallel(sense: same) link5.way
link1.std.origin coincident link6.far
link1.std.z parallel(sense: same) link6.way
