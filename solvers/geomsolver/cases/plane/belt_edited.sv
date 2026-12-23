unit mm
use std

r := 6

in std.front {
  O := point
  P := point
  Q := point
  A := point
  B := point
  C := point
  D := point
  E := point
  F := point
  fix((0, 0)) O
  fix((60, 0)) P
  fix((30, 45)) Q

  line(A, B) -> tangent
  (round_P := arc(center: P) hint(r: r)) -> tangent
  line(C, D) -> tangent
  (round_Q := arc(center: Q) hint(r: 6)) -> tangent
  line(E, F) -> tangent
  (round_O := arc(center: O) hint(r: 10)) -> tangent close

  radius(r) round_P
  radius(6) round_Q
  radius(10) round_O
}
