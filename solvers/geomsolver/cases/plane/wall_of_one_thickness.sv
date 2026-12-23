unit mm
use std

inside := 84
// one thickness, which the inner run settles
param w: Length hint(4)

in std.front {
  P0 := point
  P1 := point
  P2 := point
  P3 := point
  P4 := point
  P5 := point
  P6 := point
  O := point
  fix((0, 0)) P0
  fix((90, 0)) P1
  fix((114, 32)) P2
  fix((70, 32)) P3
  fix((46, 64)) P4
  fix((24, 64)) P5
  fix((0, 40)) P6
  fix((24, 40)) O
  Q0 := point
  Q1 := point
  Q2 := point
  Q3 := point
  Q4 := point
  Q5 := point
  Q6 := point
  p0 := line(P0, P1)
  q0 := line(Q0, Q1)
  p0 parallel q0
  p0 distance(w, side: left) q0
  p1 := line(P1, P2)
  q1 := line(Q1, Q2)
  p1 parallel q1
  p1 distance(w, side: left) q1
  p2 := line(P2, P3)
  q2 := line(Q2, Q3)
  p2 parallel q2
  p2 distance(w, side: left) q2
  p3 := line(P3, P4)
  q3 := line(Q3, Q4)
  p3 parallel q3
  p3 distance(w, side: left) q3
  p4 := line(P4, P5)
  q4 := line(Q4, Q5)
  p4 parallel q4
  p4 distance(w, side: left) q4
  p5 := line(P6, P0)
  q5 := line(Q6, Q0)
  p5 parallel q5
  p5 distance(w, side: left) q5
  corner := arc(center: O, start: Q5, end: Q6) hint(r: 20)
  corner tangent(at: start) q4
  corner tangent(at: end) q5
  length(inside) q0
}
