unit mm
use std

w := 10

in std.front {
  repeat 101 as i {
    P := point
  }
  fix((0, 0)) P[0]
  horizontal (line(P[0], P[2]))
  repeat 100 as i {
    P[i] distance(10) P[i + 1]
  }
  repeat 50 as i {
    P[2 * i] distance(10) P[2 * i + 2]
  }
  repeat 49 as i {
    P[2 * i + 1] distance(w) P[2 * i + 3]
  }
}
