unit mm
use std

in std.front {
  O := point
  E := point hint((25.5506, 15.7215))
  T := point hint((44, 8))
  fix((0, 0)) O
  O distance(30) E
  E distance(20) T
}
