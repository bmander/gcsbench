unit mm
use std

in std.front {
  O := point
  M := point
  A := point
  B := point
  C := point
  D := point
  fix((0, 0)) O
  body := line(O, M)
  length(40) body
  M distance(30) A
  O distance(32) C
  A distance(28) C
  A symmetry(body) B
  C symmetry(body) D
}
