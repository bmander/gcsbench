unit mm
use std

in std.front {
  P := point
  first := point
  second := point
  fix((0, 0)) first
  fix((30, 0)) second
  P distance(>= 25) first
  P distance(>= 25) second
}
