// Each part is an instance standing in a frame of its own; each joint is what it holds.
unit mm
use std

g := 0
r := 0
// the crown goes as the shaft does, and the spider's spin on it is the solve's: the two half axles turn with the crown,
// and by the spider's spin against one another
param spin: Angle hint(0)

component Part() {
  in std.top {
    o := point
    fix((0, 0)) o
  }
}
shaft := Part()
crown := Part()
left := Part()
right := Part()
spider := Part()

shaft.std.origin coincident std.origin
crown.std.origin coincident std.origin
left.std.origin coincident std.origin
right.std.origin coincident std.origin
spider.std.origin coincident std.origin
shaft.std.y parallel(sense: same) std.y
crown.std.x parallel(sense: same) std.x
left.std.x parallel(sense: same) std.x
right.std.x parallel(sense: same) std.x
spider.std.z parallel(sense: same) crown.std.z
std.z angle(g * 180deg / pi, about: std.y) shaft.std.z
std.y angle(11 / 41 * g * 180deg / pi, about: std.x) crown.std.y
std.y angle(r * 180deg / pi, about: std.x) right.std.y
crown.std.x angle(spin, about: crown.std.z) spider.std.x
// each half axle's wheel on the spider's
crown.std.y angle(spin * 10 / 16, about: std.x) left.std.y
crown.std.y angle(-spin * 10 / 16, about: std.x) right.std.y
