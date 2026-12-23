// Each part is an instance standing in a frame of its own; each joint is what it holds.
unit mm
use std

component Block() {
  in std.top {
    o := point
    fix((0, 0)) o
  }
  in std.front {
    grip := point
    fix((0, 10)) grip
  }
}
a := Block()
b := Block()
c := Block()

// each on the rail
a.std.origin coincident std.x
b.std.origin coincident std.x
c.std.origin coincident std.x
a.std.x parallel(sense: same) std.x
b.std.x parallel(sense: same) std.x
c.std.x parallel(sense: same) std.x
a.std.y parallel(sense: same) std.y
b.std.y parallel(sense: same) std.y
c.std.y parallel(sense: same) std.y
// none in another
a.std.origin distance(>= 20, along: std.x) b.std.origin
b.std.origin distance(>= 20, along: std.x) c.std.origin
// what the pointer takes hold of: a point in space, where the middle block has it
grip := point
grip coincident b.grip
