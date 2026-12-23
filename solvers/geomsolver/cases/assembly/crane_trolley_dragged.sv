// Each part is an instance standing in a frame of its own; each joint is what it holds.
unit mm
use std

component Part() {
  in std.top {
    o := point
    fix((0, 0)) o
  }
}
component Trolley() {
  in std.top {
    hook := point
    fix((0, 0)) hook
  }
}
jib := Part()
trolley := Trolley()

mast := point
fix((0, 0, 60)) mast
jib.std.origin coincident mast
jib.std.z parallel(sense: same) std.z
trolley.std.x parallel(sense: same) jib.std.x
trolley.std.z parallel(sense: same) jib.std.z
trolley.std.origin coincident jib.std.x
// the stops
jib.std.origin distance(>= 15, along: jib.std.x) trolley.std.origin
jib.std.origin distance(<= 50, along: jib.std.x) trolley.std.origin
// what the pointer takes hold of: a point in space, where the trolley is
hook := point
hook coincident trolley.hook
