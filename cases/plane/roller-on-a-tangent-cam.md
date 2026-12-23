+++
title = "A roller carried from face to face of a cam"
task = "move"
tags = ["cam", "contact", "composite curve"]
sends = ["t"]
size = 100
frames = 72
exact = "a circle, a line and a circle by turns, each where the roller's center crosses the cam moved out by its radius"
holds = [
  "x(F) = 0",
  "N = 45*[cos(t - pi/2), sin(t - pi/2)]",
  "nearest(cam, F) = T",
  "dist(F, T) = 10",
]

[let]
t = "2*pi*s"
ex = "[cos(t - pi/2), sin(t - pi/2)]"
ey = "turn90(ex)"
# the flanks' normals are this far to either side of the nose
lean = "acos(22/45)"
sine = "sqrt(1 - (22/45)**2)"
# how far the nose is from straight up, and to which side
psi = "t - pi"
side = "pick(psi, 1, -1)"
off0 = "abs(psi)"
# where the flank gives way to the nose
bend = "atan2(18*sine, 45 + 18*22/45)"
flank = "40/cos(lean - min(off0, lean))"
nose = "45*cos(psi) + sqrt(max(0, 18**2 - (45*sin(psi))**2))"
up = "pick(off0 - lean, 40, pick(off0 - bend, flank, nose))"

[answer]
F = "[0, up]"
N = "45*ex"
T = "F - 10*pick(off0 - lean, [0, 1], pick(off0 - bend, (22/45)*ex - side*sine*ey, unit(F - 45*ex)))"

[shapes.cam]
degree = 2
poles = [
  "30*(22/45)*ex + 30*sine*ey",
  "30*(22/45)*ex + 30*sine*ey + 30*tan((pi - lean)/3)*(-sine*ex + (22/45)*ey)",
  "30*cos(lean + 2*(pi - lean)/3)*ex + 30*sin(lean + 2*(pi - lean)/3)*ey",
  "30/cos((pi - lean)/3)*(cos(pi)*ex)",
  "30*cos(lean + 2*(pi - lean)/3)*ex - 30*sin(lean + 2*(pi - lean)/3)*ey",
  "30*(22/45)*ex - 30*sine*ey + 30*tan((pi - lean)/3)*(-sine*ex - (22/45)*ey)",
  "30*(22/45)*ex - 30*sine*ey",
  "(30*(22/45)*ex - 30*sine*ey)/2 + (45*ex + 8*(22/45)*ex - 8*sine*ey)/2",
  "45*ex + 8*(22/45)*ex - 8*sine*ey",
  "45*ex + 8*(22/45)*ex - 8*sine*ey + 8*tan(lean/2)*(sine*ex + (22/45)*ey)",
  "53*ex",
  "45*ex + 8*(22/45)*ex + 8*sine*ey + 8*tan(lean/2)*(sine*ex - (22/45)*ey)",
  "45*ex + 8*(22/45)*ex + 8*sine*ey",
  "(30*(22/45)*ex + 30*sine*ey)/2 + (45*ex + 8*(22/45)*ex + 8*sine*ey)/2",
  "30*(22/45)*ex + 30*sine*ey",
]
weights = [1, 0.7687764375394286, 1, 0.7687764375394286, 1, 0.7687764375394286, 1, 1, 1, 0.8628119403696523, 1, 0.8628119403696523, 1, 1, 1]
knots = [0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 7]

[draw]
lines = [["F", [0, 95]]]
circles = [["F", 10], [[0, 0], 2], ["N", 2]]
trace = ["F"]
+++

A cam turns about the origin. Its outline is what a string pulled tight round two circles would make: the **base**, of radius 30 about
the origin, and the **nose**, of radius 8 about $N$, 45 from the origin. So it has four faces, an arc, a straight flank, an arc and a
straight flank, each running into the next without a corner.

A roller of radius 10 rests on the cam. Its center $F$ is kept on the y axis, above the cam, and the roller touches the cam from outside
at $T$.

At the start $N$ is straight below the origin. The cam goes round once, anticlockwise, and each frame gives the angle $t$ it has turned through, from 0 to $2\pi$.
Find $F$, $N$ and $T$.

The roller touches the base, then a flank, then the nose, then the other flank, then the base again. Which face it is on is
for the solver to find: a constraint between the roller and one face is right for only part of the way round.
