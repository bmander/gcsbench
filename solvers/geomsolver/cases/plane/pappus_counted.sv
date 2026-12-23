unit mm
use std

in std.front {
  A := point
  B := point
  C := point
  D := point
  E := point
  F := point
  X := point
  Y := point
  Z := point
  fix((0, 0)) A
  fix((40, 0)) B
  C coincident line(A, B)
  F coincident line(D, E)
  X coincident line(A, E)
  X coincident line(D, B)
  Y coincident line(A, F)
  Y coincident line(D, C)
  Z coincident line(B, F)
  Z coincident line(E, C)
  Z coincident line(X, Y)
}
