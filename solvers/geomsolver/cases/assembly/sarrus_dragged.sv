// Each part is an instance standing in a frame of its own; each hinge is what it holds.
unit mm
use std

component Plate() {
  in std.top {
    end := point
    fix((15, 0)) end
  }
}
component Top() {
  in std.top {
    grip := point
    side := point
    back := point
    fix((0, 0)) grip
    fix((10, 0)) side
    fix((0, 10)) back
    way := line(back, hint((-10, 10)))
    length(10) way
    horizontal way
  }
}
lower1 := Plate()
upper1 := Plate()
lower2 := Plate()
upper2 := Plate()
top := Top()

in std.top {
  side := point
  back := point
  left := point
  fix((10, 0)) side
  fix((0, 10)) back
  fix((-10, 10)) left
  way := line(back, left)
}

// one pair
lower1.std.origin coincident side
lower1.std.y parallel(sense: same) std.y
upper1.std.origin coincident lower1.end
upper1.std.y parallel(sense: same) lower1.std.y
upper1.end coincident top.side
upper1.std.y parallel(sense: same) top.std.y
// and the other
lower2.std.origin coincident back
lower2.std.y parallel(sense: same) way
upper2.std.origin coincident lower2.end
upper2.std.y parallel(sense: same) lower2.std.y
upper2.end coincident top.back
upper2.std.y parallel(sense: same) top.way
// what the pointer takes hold of: a point in space, where the top is
grip := point
grip coincident top.grip
