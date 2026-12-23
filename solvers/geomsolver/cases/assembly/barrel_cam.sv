// Each part is an instance standing in a frame of its own; each joint is what it holds.
unit mm
use std

param theta: Angle over (-360deg, 0deg)

// a spline here is a cubic, so the quadratic groove is raised to one: the same curve, its inner poles
// drawn `k` of the way out
k := 2 - sqrt(2)
heavy := (1 + sqrt(2)) / 3

component Drum() {
  k0 := point hint((20, 0, 15))
  k1 := point hint((20, 11.7, 23.8))
  k2 := point hint((11.7, 20, 36.2))
  k3 := point hint((0, 20, 45))
  k4 := point hint((-11.7, 20, 40.6))
  k5 := point hint((-20, 11.7, 34.4))
  k6 := point hint((-20, 0, 30))
  k7 := point hint((-20, -11.7, 24.1))
  k8 := point hint((-11.7, -20, 15.9))
  k9 := point hint((0, -20, 10))
  k10 := point hint((11.7, -20, 11.5))
  k11 := point hint((20, -11.7, 13.5))
  std.origin distance(20, along: std.x) k0
  std.origin distance(0, along: std.y) k0
  std.origin distance(15, along: std.z) k0
  std.origin distance(20, along: std.x) k1
  std.origin distance(20 * k, along: std.y) k1
  std.origin distance(15 + 15 * k, along: std.z) k1
  std.origin distance(20 * k, along: std.x) k2
  std.origin distance(20, along: std.y) k2
  std.origin distance(45 - 15 * k, along: std.z) k2
  std.origin distance(0, along: std.x) k3
  std.origin distance(20, along: std.y) k3
  std.origin distance(45, along: std.z) k3
  std.origin distance(-20 * k, along: std.x) k4
  std.origin distance(20, along: std.y) k4
  std.origin distance(45 - 7.5 * k, along: std.z) k4
  std.origin distance(-20, along: std.x) k5
  std.origin distance(20 * k, along: std.y) k5
  std.origin distance(30 + 7.5 * k, along: std.z) k5
  std.origin distance(-20, along: std.x) k6
  std.origin distance(0, along: std.y) k6
  std.origin distance(30, along: std.z) k6
  std.origin distance(-20, along: std.x) k7
  std.origin distance(-20 * k, along: std.y) k7
  std.origin distance(30 - 10 * k, along: std.z) k7
  std.origin distance(-20 * k, along: std.x) k8
  std.origin distance(-20, along: std.y) k8
  std.origin distance(10 + 10 * k, along: std.z) k8
  std.origin distance(0, along: std.x) k9
  std.origin distance(-20, along: std.y) k9
  std.origin distance(10, along: std.z) k9
  std.origin distance(20 * k, along: std.x) k10
  std.origin distance(-20, along: std.y) k10
  std.origin distance(10 + 2.5 * k, along: std.z) k10
  std.origin distance(20, along: std.x) k11
  std.origin distance(-20 * k, along: std.y) k11
  std.origin distance(15 - 2.5 * k, along: std.z) k11
  groove := spline(k0, k1, k2, k3, k4, k5, k6, k7, k8, k9, k10, k11, k0) knots [0, 0, 0, 0, 1, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 4, 4] weights [1, heavy, heavy, 1, heavy, heavy, 1, heavy, heavy, 1, heavy, heavy, 1]
}
component Slide() {
  in std.top {
    tip := point
    fix((0, 0)) tip
  }
}
drum := Drum()
slide := Slide()
drum.std.origin coincident std.origin
drum.std.z parallel(sense: same) std.z
std.x angle(theta, about: std.z) drum.std.x
slide.std.x parallel(sense: same) std.x
slide.std.z parallel(sense: same) std.z
std.origin distance(20, along: std.x) slide.std.origin
std.origin distance(0, along: std.y) slide.std.origin
slide.tip coincident drum.groove
