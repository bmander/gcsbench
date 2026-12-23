// Each part is an instance standing in a frame of its own; each joint is what it holds.
unit mm
use std

param t: Angle over (-30deg, 30deg)

component Drive() {
  in std.top {
    o := point
    fix((0, 0)) o
    repeat 6 as i {
      end := point
      fix((45 * cos(i * 60deg), 45 * sin(i * 60deg))) end
      slot := line(o, end)
    }
  }
}
component Blade() {
  in std.top {
    pin := point
    fix((30, 0)) pin
  }
}
drive := Drive()
drive.std.origin coincident std.origin
drive.std.z parallel(sense: same) std.z
std.x angle(t, about: std.z) drive.std.x

in std.top {
  repeat 6 as i {
    pivot := point
    fix((50 * cos(i * 60deg), 50 * sin(i * 60deg))) pivot
  }
}
b1 := Blade()
b2 := Blade()
b3 := Blade()
b4 := Blade()
b5 := Blade()
b6 := Blade()
b1.std.origin coincident pivot[0]
b1.std.z parallel(sense: same) std.z
b1.pin coincident drive.slot[0]
b2.std.origin coincident pivot[1]
b2.std.z parallel(sense: same) std.z
b2.pin coincident drive.slot[1]
b3.std.origin coincident pivot[2]
b3.std.z parallel(sense: same) std.z
b3.pin coincident drive.slot[2]
b4.std.origin coincident pivot[3]
b4.std.z parallel(sense: same) std.z
b4.pin coincident drive.slot[3]
b5.std.origin coincident pivot[4]
b5.std.z parallel(sense: same) std.z
b5.pin coincident drive.slot[4]
b6.std.origin coincident pivot[5]
b6.std.z parallel(sense: same) std.z
b6.pin coincident drive.slot[5]
