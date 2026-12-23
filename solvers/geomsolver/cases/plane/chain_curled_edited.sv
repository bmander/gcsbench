unit mm
use std

// in radians
a := 0.08726646259971647

in std.front {
  repeat 13 as i {
    P := point
  }
  fix((0, 0)) P[0]
  repeat 12 as i {
    link := line(P[i], P[i + 1])
    length(10) link
  }
  horizontal link[0]
  repeat 11 as i {
    link[i] angle(a * 180deg / pi) link[i + 1]
  }
}
