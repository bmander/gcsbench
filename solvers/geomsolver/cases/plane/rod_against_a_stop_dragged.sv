unit mm
use std

in std.front {
  P := point hint((20, 0))
  Q := point hint((0, 45.8257569495584))
  P coincident std.x
  Q coincident std.z
  P distance(50) Q
  std.origin distance(>= 14, along: up) Q
}
