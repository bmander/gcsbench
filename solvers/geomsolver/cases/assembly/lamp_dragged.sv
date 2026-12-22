// Each part is an instance standing in a frame of its own, drawn in the plane its hinges cross;
// each hinge is what it holds.
unit mm
use std

component Bar() {
  in std.front {
    far := point
    fix((20, 0)) far
  }
}
component Elbow() {
  in std.front {
    low := point
    fix((-4, 0)) low
    high := point
    fix((0, 4)) high
  }
}
component Head() {
  in std.front {
    high := point
    fix((0, 4)) high
    bulb := point
    fix((6, -2)) bulb
  }
}
arm := Bar()
stay := Bar()
elbow := Elbow()
boom := Bar()
link := Bar()
head := Head()

// on the desk
in std.front {
  foot := point
  fix((-4, 0)) foot
}
arm.std.origin coincident std.origin
arm.std.y parallel(sense: same) std.y
stay.std.origin coincident foot
stay.std.y parallel(sense: same) std.y
// the lower parallelogram
elbow.std.origin coincident arm.far
elbow.std.y parallel(sense: same) arm.std.y
elbow.low coincident stay.far
// and the upper
boom.std.origin coincident elbow.std.origin
boom.std.y parallel(sense: same) elbow.std.y
link.std.origin coincident elbow.high
link.std.y parallel(sense: same) elbow.std.y
head.std.origin coincident boom.far
head.std.y parallel(sense: same) boom.std.y
head.high coincident link.far
// what the pointer takes hold of: a point in space, where the bulb is
bulb := point
bulb coincident head.bulb
