// Each part is an instance standing in a frame of its own; each joint is what it holds.
unit mm
use std

ux := -0.8660254
uy := 0.0087262
uz := 0.4999238

component Fork() {
  in std.side {
    axle := point
    fix((0, 10)) axle
  }
}
component Tube() {
  in std.top {
    middle := point
    fix((0, 0)) middle
  }
}
fork := Fork()
tube := Tube()

here := point
there := point
fix((0, 0, 0)) here
fix((10 * ux, 10 * uy, 10 * uz)) there
star := line(here, there)

// the fork on its pillar
fork.std.origin coincident std.origin
fork.std.z parallel(sense: same) std.z
// the tube between its arms, and on the star
tube.std.origin coincident fork.axle
tube.std.y parallel(sense: same) fork.std.y
tube.std.x parallel(sense: same) star
