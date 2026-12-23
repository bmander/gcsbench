unit mm
use std

in std.front {
  K := point
  L := point
  M := point
  N := point
  A := point
  B := point
  C := point
  D := point
  E := point
  F := point
  G := point
  H := point
  fix((0, 0)) K

  horizontal (bottom := line(A, B)) -> tangent
  (low_right := arc(center: L) hint(r: 5)) -> tangent
  vertical (right := line(C, D)) -> tangent
  (high_right := arc(center: M) hint(r: 5)) -> tangent
  horizontal (top := line(E, F)) -> tangent
  (high_left := arc(center: N) hint(r: 5)) -> tangent
  vertical (left := line(G, H)) -> tangent
  (low_left := arc(center: K) hint(r: 5)) -> tangent close

  radius(5) low_left
  low_left equal low_right equal high_right equal high_left
}
