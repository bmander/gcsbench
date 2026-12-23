unit mm
use std

// The outline in one curve, since a contact holds on one: eight pieces, each an arc or a flank, end to end, clockwise
// from the back of the base. A spline here is a cubic, so an arc of `2 * h`, a quadratic with cos(h) for its middle weight,
// is raised to one. The knots are as far apart as the pieces are long.
t := 0
way := (t * 180 / pi - 90) * 1deg
// the flanks meet both circles this far round from the nose
lean := acos((30 - 8) / 45)
h := (180deg - lean) / 4
k := lean / 2
wide := (1 + 2 * cos(h)) / 3
near := (1 + 2 * cos(k)) / 3

in std.front {
  N := point hint((0, -45))
  fix((45 * cos(way), 45 * sin(way))) N
  q0 := point
  fix((30 * cos(way + 180deg), 30 * sin(way + 180deg))) q0
  q1 := point
  fix((30 * (2 * cos(way + 180deg + h) + cos(way + 180deg)) / (3 * wide), 30 * (2 * sin(way + 180deg + h) + sin(way + 180deg)) / (3 * wide))) q1
  q2 := point
  fix((30 * (2 * cos(way + 180deg + h) + cos(way + 180deg + 2 * h)) / (3 * wide), 30 * (2 * sin(way + 180deg + h) + sin(way + 180deg + 2 * h)) / (3 * wide))) q2
  q3 := point
  fix((30 * cos(way + 180deg + 2 * h), 30 * sin(way + 180deg + 2 * h))) q3
  q4 := point
  fix((30 * (2 * cos(way + 180deg + 2 * h + h) + cos(way + 180deg + 2 * h)) / (3 * wide), 30 * (2 * sin(way + 180deg + 2 * h + h) + sin(way + 180deg + 2 * h)) / (3 * wide))) q4
  q5 := point
  fix((30 * (2 * cos(way + 180deg + 2 * h + h) + cos(way + 360deg - lean)) / (3 * wide), 30 * (2 * sin(way + 180deg + 2 * h + h) + sin(way + 360deg - lean)) / (3 * wide))) q5
  q6 := point
  fix((30 * cos(way + 360deg - lean), 30 * sin(way + 360deg - lean))) q6
  q7 := point
  fix(((2 * (30 * cos(way + 360deg - lean)) + 1 * (45 * cos(way) + 8 * cos(way + 360deg - lean))) / 3, (2 * (30 * sin(way + 360deg - lean)) + 1 * (45 * sin(way) + 8 * sin(way + 360deg - lean))) / 3)) q7
  q8 := point
  fix(((1 * (30 * cos(way + 360deg - lean)) + 2 * (45 * cos(way) + 8 * cos(way + 360deg - lean))) / 3, (1 * (30 * sin(way + 360deg - lean)) + 2 * (45 * sin(way) + 8 * sin(way + 360deg - lean))) / 3)) q8
  q9 := point
  fix((45 * cos(way) + 8 * cos(way + 360deg - lean), 45 * sin(way) + 8 * sin(way + 360deg - lean))) q9
  q10 := point
  fix((45 * cos(way) + 8 * (2 * cos(way + 360deg - lean + k) + cos(way + 360deg - lean)) / (3 * near), 45 * sin(way) + 8 * (2 * sin(way + 360deg - lean + k) + sin(way + 360deg - lean)) / (3 * near))) q10
  q11 := point
  fix((45 * cos(way) + 8 * (2 * cos(way + 360deg - lean + k) + cos(way + 360deg)) / (3 * near), 45 * sin(way) + 8 * (2 * sin(way + 360deg - lean + k) + sin(way + 360deg)) / (3 * near))) q11
  q12 := point
  fix((45 * cos(way) + 8 * cos(way + 360deg), 45 * sin(way) + 8 * sin(way + 360deg))) q12
  q13 := point
  fix((45 * cos(way) + 8 * (2 * cos(way + 0deg + k) + cos(way + 0deg)) / (3 * near), 45 * sin(way) + 8 * (2 * sin(way + 0deg + k) + sin(way + 0deg)) / (3 * near))) q13
  q14 := point
  fix((45 * cos(way) + 8 * (2 * cos(way + 0deg + k) + cos(way + lean)) / (3 * near), 45 * sin(way) + 8 * (2 * sin(way + 0deg + k) + sin(way + lean)) / (3 * near))) q14
  q15 := point
  fix((45 * cos(way) + 8 * cos(way + lean), 45 * sin(way) + 8 * sin(way + lean))) q15
  q16 := point
  fix(((2 * (45 * cos(way) + 8 * cos(way + lean)) + 1 * (30 * cos(way + lean))) / 3, (2 * (45 * sin(way) + 8 * sin(way + lean)) + 1 * (30 * sin(way + lean))) / 3)) q16
  q17 := point
  fix(((1 * (45 * cos(way) + 8 * cos(way + lean)) + 2 * (30 * cos(way + lean))) / 3, (1 * (45 * sin(way) + 8 * sin(way + lean)) + 2 * (30 * sin(way + lean))) / 3)) q17
  q18 := point
  fix((30 * cos(way + lean), 30 * sin(way + lean))) q18
  q19 := point
  fix((30 * (2 * cos(way + lean + h) + cos(way + lean)) / (3 * wide), 30 * (2 * sin(way + lean + h) + sin(way + lean)) / (3 * wide))) q19
  q20 := point
  fix((30 * (2 * cos(way + lean + h) + cos(way + lean + 2 * h)) / (3 * wide), 30 * (2 * sin(way + lean + h) + sin(way + lean + 2 * h)) / (3 * wide))) q20
  q21 := point
  fix((30 * cos(way + lean + 2 * h), 30 * sin(way + lean + 2 * h))) q21
  q22 := point
  fix((30 * (2 * cos(way + lean + 2 * h + h) + cos(way + lean + 2 * h)) / (3 * wide), 30 * (2 * sin(way + lean + 2 * h + h) + sin(way + lean + 2 * h)) / (3 * wide))) q22
  q23 := point
  fix((30 * (2 * cos(way + lean + 2 * h + h) + cos(way + 180deg)) / (3 * wide), 30 * (2 * sin(way + lean + 2 * h + h) + sin(way + 180deg)) / (3 * wide))) q23
  cam := spline(q0, q23, q22, q21, q20, q19, q18, q17, q16, q15, q14, q13, q12, q11, q10, q9, q8, q7, q6, q5, q4, q3, q2, q1, q0) knots [0.0, 0.0, 0.0, 0.0, 31.23, 31.23, 31.23, 62.45, 62.45, 62.45, 101.71, 101.71, 101.71, 110.19, 110.19, 110.19, 118.67, 118.67, 118.67, 157.92, 157.92, 157.92, 189.15, 189.15, 189.15, 220.37, 220.37, 220.37, 220.37] weights [1, wide, wide, 1, wide, wide, 1, 1, 1, 1, near, near, 1, near, near, 1, 1, 1, 1, wide, wide, 1, wide, wide, 1]
  F := point hint((0, 40))
  T := point hint((0, 30))
  F coincident std.z
  std.origin distance(>= 0, along: up) F
  T distance(>= 0, along: up) F
  roller := circle(center: F) hint(r: 10)
  radius(10) roller
  T coincident cam
  T coincident roller
  touch := line(T, hint((10, 30)))
  length(10) touch
  cam tangent(at: T) touch
  touch tangent(at: p1) roller
}
