unit mm
use std

in std.front {
  O := point
  U := point hint((16.18, 0))
  V := point hint((0, -11.76))
  T := point hint((28.32, 8.82))
  fix((0, 0)) O
  horizontal (line(O, U))
  vertical (line(O, V))
  bar := line(V, U)
  length(20) bar
  T coincident bar
  U distance(15) T
}
