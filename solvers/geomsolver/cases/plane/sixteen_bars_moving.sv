unit mm
use std

w := 80

in std.front {
  repeat 4 as i {
    A := point
    B := point
  }
  fix((0, 0)) A[0]
  A[1] coincident std.x
  A[0] distance(w) A[1]
  repeat 4 as i {
    A[i] distance(sqrt(881)) B[i]
  }
  A[0] distance(sqrt(3281)) B[1]
  A[1] distance(sqrt(3281)) B[0]
  A[2] distance(sqrt(3281)) B[3]
  A[3] distance(sqrt(3281)) B[2]
  A[0] distance(sqrt(3761)) B[3]
  A[3] distance(sqrt(3761)) B[0]
  A[1] distance(sqrt(3761)) B[2]
  A[2] distance(sqrt(3761)) B[1]
  A[0] distance(sqrt(6161)) B[2]
  A[2] distance(sqrt(6161)) B[0]
  A[1] distance(sqrt(6161)) B[3]
  A[3] distance(sqrt(6161)) B[1]
}
