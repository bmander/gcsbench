unit mm
use std

k0 := point
k1 := point
k2 := point
k3 := point
fix((0, 0, 0)) k0
fix((0, 41, 28)) k1
fix((52, 36, 14)) k2
fix((71, -17, 42)) k3
wire := spline(k0, k1, k2, k3) weights [1, 3, 3, 1]

P := point hint((20, 32, 20))
C := point hint((20, 5, 15))
P coincident wire
wire curvature(at: P) C
std.origin distance(21, along: std.z) C
