// Each part is an instance standing in a frame of its own; each hinge is what it holds.
unit mm
use std

py := -40

component Turret() {
  in std.front {
    shoulder := point
    fix((0, 40)) shoulder
  }
}
component Bar() {
  in std.top {
    end := point
    fix((50, 0)) end
  }
}
component Joint() {
  in std.top {
    o := point
    fix((0, 0)) o
  }
}
turret := Turret()
upper := Bar()
fore := Bar()
roll := Joint()
pitch := Joint()
tool := Joint()
turret.std.origin coincident std.origin
turret.std.z parallel(sense: same) std.z
upper.std.origin coincident turret.shoulder
upper.std.y parallel(sense: same) turret.std.y
fore.std.origin coincident upper.end
fore.std.y parallel(sense: same) upper.std.y
roll.std.origin coincident fore.end
roll.std.x parallel(sense: same) fore.std.x
pitch.std.origin coincident roll.std.origin
pitch.std.y parallel(sense: same) roll.std.y
tool.std.origin coincident pitch.std.origin
tool.std.x parallel(sense: same) pitch.std.x
// the tool, carried without being turned
o := point
ahead := point
fix((0, 0, 0)) o
fix((80, 0, -60)) ahead
way := line(o, ahead)
tool.std.x parallel(sense: same) way
tool.std.y parallel(sense: same) std.y
std.origin distance(80, along: std.x) tool.std.origin
std.origin distance(py, along: std.y) tool.std.origin
std.origin distance(44, along: std.z) tool.std.origin
