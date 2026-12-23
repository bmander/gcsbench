unit mm
use std

component Door() {
  in std.side {
    low := point
    high := point
    fix((0, 3)) low
    fix((0, 17)) high
  }
}
door := Door()

in std.side {
  low := point
  high := point
  fix((0, 3)) low
  fix((0, 17)) high
}

door.low coincident low
door.std.z parallel(sense: same) std.z
door.high coincident high
door.std.z parallel(sense: same) std.z
