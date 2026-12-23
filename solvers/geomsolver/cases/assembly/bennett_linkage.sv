// Each part is an instance standing in a frame of its own, with its far hinge drawn on it: a point,
// and a line along the axis.
unit mm
use std

t := 1.5707963267948966

component Short() {
  in std.top {
    far := point
    fix((10, 0)) far
  }
  in std.side {
    o := point
    away := point
    fix((0, 0)) o
    fix((-5, 5 * sqrt(3))) away
    way := line(o, away)
  }
}
component Long() {
  in std.top {
    far := point
    fix((20, 0)) far
    o := point
    away := point
    fix((0, 0)) o
    fix((0, -10)) away
    way := line(o, away)
  }
}
crank := Short()
coupler := Long()
follower := Short()

in std.top {
  post := point
  fix((-20, 0)) post
}

// the crank on the ground, at t radians
crank.std.origin coincident std.origin
crank.std.z parallel(sense: same) std.z
std.x angle(t * 180deg / pi, about: std.z) crank.std.x
// round the ring
coupler.std.origin coincident crank.far
coupler.std.z parallel(sense: same) crank.way
follower.std.origin coincident coupler.far
follower.std.z parallel(sense: same) coupler.way
// and back to the ground
follower.far coincident post
follower.way parallel(sense: same) std.y
