unit mm
use std

w := 21.7

in std.front {
  repeat 110 as i {
    A := point
  }
  repeat 110 as i {
    B := point
  }
  fix((0, 0)) A[0]
  A[0] distance(w) A[2]
  A[2] coincident std.x
  repeat 10 as r {
    repeat 10 as c {
      A[11 * r + c] distance(10) B[10 * r + c + 10]
      B[10 * r + c + 10] distance(10) A[11 * r + c + 1]
      A[11 * r + c + 1] distance(10) B[10 * r + c]
      B[10 * r + c] distance(10) A[11 * r + c]
      A[11 * r + c] distance(sqrt(200)) A[11 * r + c + 1]
    }
  }
}
