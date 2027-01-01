+++
title = "A ball driven off the equator of a revolved channel"
task = "move"
tags = ["NURBS surface", "revolution", "tangent", "sphere"]
sends = ["az", "zh"]
size = 80
frames = 48
exact = "the inward normal offset of the wall intersects the driven center height in the driven meridian"
holds = [
  "z(O) = zh",
  "phase(atan2(y(O), x(O)) - az) = 0",
  "nearest(channel, T) = T",
  "nearest(channel, O) = T",
  "dist(O, T) = 5",
  "dot(unit(O - T), normal(channel, T)) = 1",
]

[shapes.channel]
degrees = [3, 2]
knots = [[0, 0, 0, 0, 0.5, 1, 1, 1, 1], [0, 0, 0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1, 1, 1]]
poles = [
  [[30, 0, 0], [30, 30, 0], [0, 30, 0], [-30, 30, 0], [-30, 0, 0], [-30, -30, 0], [0, -30, 0], [30, -30, 0], [30, 0, 0]],
  [[33.5, 0, 10], [33.5, 33.5, 10], [0, 33.5, 10], [-33.5, 33.5, 10], [-33.5, 0, 10], [-33.5, -33.5, 10], [0, -33.5, 10], [33.5, -33.5, 10], [33.5, 0, 10]],
  [[34, 0, 20], [34, 34, 20], [0, 34, 20], [-34, 34, 20], [-34, 0, 20], [-34, -34, 20], [0, -34, 20], [34, -34, 20], [34, 0, 20]],
  [[33.5, 0, 30], [33.5, 33.5, 30], [0, 33.5, 30], [-33.5, 33.5, 30], [-33.5, 0, 30], [-33.5, -33.5, 30], [0, -33.5, 30], [33.5, -33.5, 30], [33.5, 0, 30]],
  [[30, 0, 40], [30, 30, 40], [0, 30, 40], [-30, 30, 40], [-30, 0, 40], [-30, -30, 40], [0, -30, 40], [30, -30, 40], [30, 0, 40]],
]
weights = [[1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1], [1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1], [1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1], [1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1], [1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1]]

[let]
az = "2*pi*s - pi/6"
t = "0.35 + 0.25*s"
r = "30 + t*(10.5 + t*(-9.75 + 3*t))"
h = "t*(30 + t*(-15 + 5*t))"
dr = "10.5 + t*(-19.5 + 9*t)"
dh = "30 + t*(-30 + 15*t)"
speed = "hypot(dr, dh)"
rho = "r - 5*dh/speed"
zh = "h + 5*dr/speed"

[answer]
O = "[rho*cos(az), rho*sin(az), zh]"
T = "[r*cos(az), r*sin(az), h]"

[draw]
balls = [["O", 5]]
trace = ["T", "O"]
+++

A ball of radius 5 touches the inside of the same revolved cubic wall as the equatorial
case. Each frame gives the center's height and azimuth. Find its radial coordinate and
the contact point. The motion crosses the angular seam and the wall normal has a
nonzero axial component throughout.

In the reference, the first knot span is written in local parameter $t$ as
$r=30+10.5t-9.75t^2+3t^3$ and $h=30t-15t^2+5t^3$. The inward normal
in the meridian is $(-h',r')/\sqrt{h'^2+r'^2}$. The offset height is strictly
increasing for $0.35 \le t \le 0.60$, so it specifies a single contact in this
interval. The grader independently checks the closest point on the NURBS surface.
