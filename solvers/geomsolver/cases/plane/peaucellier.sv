unit mm
use std

param t: Angle over (-40deg, 40deg)

in std.front {
  O := point
  M := point
  P := point hint((32, 0))
  Q := point hint((65.625, 0))
  E := point hint((48.8125, 10.8324))
  F := point hint((48.8125, -10.8324))
  fix((0, 0)) O
  fix((16, 0)) M
  ground := line(O, M)
  crank := line(M, P)
  ground angle(t) crank
  length(16) crank
  O distance(50) E
  O distance(50) F
  P distance(20) E
  P distance(20) F
  Q distance(20) E
  Q distance(20) F
}
