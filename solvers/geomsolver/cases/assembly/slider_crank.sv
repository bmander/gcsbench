// Each part is an instance standing in a frame of its own; each joint is what it holds.
unit mm
use std

param t: Angle over (0deg, 360deg)

component Crank() {
  in std.top {
    pin := point
    fix((10, 0)) pin
  }
}
component Rod() {
  in std.top {
    small := point
    fix((30, 0)) small
  }
}
component Piston() {
  in std.top {
    pin := point
    fix((0, 0)) pin
  }
}
crank := Crank()
rod := Rod()
piston := Piston()

// the crank on its shaft, driven
crank.std.origin coincident std.origin
crank.std.z parallel(sense: same) std.z
std.x angle(t, about: std.z) crank.std.x
// the crank's pin
rod.std.origin coincident crank.pin
rod.std.z parallel(sense: same) crank.std.z
// the piston's pin
piston.std.origin coincident rod.small
piston.std.z parallel(sense: same) rod.std.z
// the piston in its bore
piston.std.origin coincident std.x
piston.std.x parallel(sense: same) std.x
