unit mm
use std

in std.front {
  ring 6 about std.origin {
    T := point
    N := point
    T distance(18) N
    N distance(30) next.T
  }
}
