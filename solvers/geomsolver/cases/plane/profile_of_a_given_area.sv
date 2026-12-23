unit mm
use std
use std.solids
use std.measures (volume)

area := 1900

in std.front {
  A := point
  B := point
  fix((-30, 0)) A
  fix((30, 0)) B
  T := point hint((18.8, 38.4))
  S := point hint((-18.8, 38.4))
  O := point hint((0, 32.916666666666664))
  e := point
  w := point
  fix((29.72, 0.96)) e
  fix((-29.72, 0.96)) w
  base := line(A, B)
  right_side := line(B, T)
  top := arc(center: O, start: T, end: S) hint(r: 19.583333333333332)
  left_side := line(S, A)
  e coincident right_side
  w coincident left_side
  top tangent(at: start) right_side
  top tangent(at: end) left_side
}
inside := face(base, right_side, top, left_side)
// measured as a plate of thickness 1
plate := solid(std.solids.Prism(inside, from: 0mm, to: 1mm))
volume(area * 1mm^3) plate
