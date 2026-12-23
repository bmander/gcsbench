// Each part is an instance standing in a frame of its own; each joint is what it holds.
unit mm
use std

param t: Angle over (0deg, 1440deg)

component Part() {
  in std.top {
    o := point
    fix((0, 0)) o
  }
}
screw := Part()
right := Part()
left := Part()
head := Part()

// the screw, driven, level over the origin
std.x parallel(sense: same) screw.std.x
std.y angle(t, about: std.x) screw.std.y
// the nuts, one thread right-handed and the other left
right.std.x parallel(sense: same) std.x
right.std.y parallel(sense: same) std.y
left.std.x parallel(sense: same) std.x
left.std.y parallel(sense: same) std.y
right.std.origin coincident screw.std.x
left.std.origin coincident screw.std.x
screw.std.origin distance(52 - 10 * t / 360deg, along: screw.std.x) right.std.origin
left.std.origin distance(52 - 10 * t / 360deg, along: screw.std.x) screw.std.origin
// the head
head.std.x parallel(sense: same) std.x
head.std.y parallel(sense: same) std.y
head.std.origin coincident std.z
// the arms, in the plane of the jack
right.std.origin coincident std.front
std.origin distance(60) right.std.origin
std.origin distance(60) left.std.origin
right.std.origin distance(60) head.std.origin
left.std.origin distance(60) head.std.origin
