unit mm
use std

gap := 0.5

in std.front {
  O := point
  X := point
  Y := point
  fix((0, 0)) O
  fix((1, 0)) X
  fix((0, 1)) Y
  x := line(O, X)
  y := line(O, Y)

  P0 := point hint((0, 0.5))
  P1 := point hint((9.983, 0.5))
  P2 := point hint((19.967, 0.998))
  P3 := point hint((29.95, 1.998))

  // The position and first derivative of the offset are read at each end.
  // The signed normal is (-0.1*t, 1)/sqrt(1 + 0.01*t^2).
  o1 := sqrt(1.01)
  rate := o1^3
  O distance(0, along: x) P0
  O distance(gap, along: y) P0
  O distance(30 - 0.1*gap/o1, along: x) P3
  O distance(1.5 + gap/o1, along: y) P3
  P0 distance(10 - (0.1/3)*gap, along: x) P1
  P0 distance(0, along: y) P1
  P2 distance(10 - (0.1/3)*gap/rate, along: x) P3
  P2 distance(1 - (0.01/3)*gap/rate, along: y) P3
}
