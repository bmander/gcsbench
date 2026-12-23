unit mm
use std

in std.front {
  a0 := point
  a1 := point
  a2 := point
  a3 := point
  fix((-20, 10)) a0
  fix((20 / 3, -50 / 3)) a1
  fix((100 / 3, 10)) a2
  fix((60, 90)) a3
  parabola := spline(a0, a1, a2, a3)
  // a quadratic of the weights 1, 2.6, 1 raised to a cubic of the weights 1, 6.2 / 3, 6.2 / 3, 1
  b0 := point
  b1 := point
  b2 := point
  b3 := point
  fix((71.6, 9.075)) b0
  fix(((71.6 + 5.2 * (30 + 16 / 2.6)) / 6.2, (9.075 + 5.2 * 37.875) / 6.2)) b1
  fix(((71.6 + 5.2 * (30 + 16 / 2.6)) / 6.2, (66.675 + 5.2 * 37.875) / 6.2)) b2
  fix((71.6, 66.675)) b3
  hyperbola := spline(b0, b1, b2, b3) weights [1, 6.2 / 3, 6.2 / 3, 1]
  P := point
  Q := point
  touch := line(P, Q)
  P coincident parabola
  Q coincident hyperbola
  parabola tangent(at: P) touch
  hyperbola tangent(at: Q) touch
}
