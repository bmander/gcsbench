unit mm
use std

w := 10

repeat 23 as i {
  P := point
}
fix((0, 0, 0)) P[0]
P[1] coincident std.x
P[2] coincident std.top
repeat 22 as i {
  P[i] distance(10) P[i + 1]
}
repeat 21 as i {
  P[i] distance(10) P[i + 2]
}
repeat 20 as i {
  P[i] distance(w) P[i + 3]
}
