unit mm
use std

gap := 5

in std.front {
  O := point
  F0 := point
  F1 := point
  F2 := point
  fix((0, 0)) O
  fix((30, 0)) F0
  fix((30 / sqrt(2), 30 / sqrt(2))) F1
  fix((0, 30)) F2
  x := line(O, F0)
  y := line(O, F2)
  diagonal := line(O, F1)

  Q0 := point hint((35, 0))
  Q1 := point hint((35, 35))
  Q2 := point hint((0, 35))
  R := point hint((24.75, 24.75))

  // The held quarter circle gives the three feet and their outward normals.
  Q0 coincident x
  R coincident diagonal
  Q2 coincident y
  F0 distance(gap, along: x) Q0
  F1 distance(gap, along: diagonal) R
  F2 distance(gap, along: y) Q2
  Q1 coincident diagonal

  // Raise the upper rational quadratic to a cubic in homogeneous coordinates.
  twice_w := sqrt(2)
  weight_sum := 1 + twice_w
  middle_weight := weight_sum / 3
  C1 := point hint((35, 20.5))
  C2 := point hint((20.5, 35))
  leg0 := line(Q0, Q1)
  leg2 := line(Q2, Q1)
  C1 coincident(t == twice_w / weight_sum) leg0
  C2 coincident(t == twice_w / weight_sum) leg2
  high := spline(Q0, C1, C2, Q2) weights [1, middle_weight, middle_weight, 1]
  R coincident(t == 0.5) high
}
