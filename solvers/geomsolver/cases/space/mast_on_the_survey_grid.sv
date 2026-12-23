unit mm
use std

w := 10

repeat 11 as i {
  P := point
}
fix((552317, 4180264, 312)) P[0]
P[0] distance(0, along: std.y) P[1]
P[0] distance(0, along: std.z) P[1]
P[0] distance(0, along: std.z) P[2]
repeat 10 as i {
  P[i] distance(10) P[i + 1]
}
repeat 9 as i {
  P[i] distance(10) P[i + 2]
}
repeat 8 as i {
  P[i] distance(w) P[i + 3]
}
