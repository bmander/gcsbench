+++
title = "An ellipse turned in a corner"
task = "move"
tags = ["ellipse", "tangent", "angle"]
sends = ["phi"]
size = 100
frames = 48
exact = "x² = 2500 cos²φ + 900 sin²φ and y² = 2500 sin²φ + 900 cos²φ, so C keeps √3400 from the corner"
tex = 'C = \left(\sqrt{2500\cos^2\varphi + 900\sin^2\varphi},\ \sqrt{2500\sin^2\varphi + 900\cos^2\varphi}\right)'
holds = [
  "dist(C, A) = 50",
  "dist(C, B) = 30",
  "dot(unit(A - C), unit(B - C)) = 0",
  "cross([cos(phi), sin(phi)], A - C) = 0",
  "y(P) = 0",
  "x(Q) = 0",
  "nearest(rim, P) = P",
  "nearest(rim, Q) = Q",
  "dot(tangent(rim, P), [0, 1]) = 0",
  "dot(tangent(rim, Q), [1, 0]) = 0",
]

[let]
phi = "2*pi*s"
cx = "sqrt(2500*cos(phi)**2 + 900*sin(phi)**2)"
cy = "sqrt(2500*sin(phi)**2 + 900*cos(phi)**2)"
skew = "1600*sin(phi)*cos(phi)"

[shapes.rim]
degree = 2
poles = ["A", "A + B - C", "B", "B + C - A", "2*C - A", "3*C - A - B", "2*C - B", "A + C - B", "A"]
weights = [1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1]
knots = [0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 4]

[answer]
C = ["cx", "cy"]
A = "C + [cos(phi), sin(phi)]*50"
B = "C + [-sin(phi), cos(phi)]*30"
P = ["cx - skew/cy", 0]
Q = [0, "cy - skew/cx"]

[draw]
lines = [[[0, 0], [90, 0]], [[0, 0], [0, 90]], ["C", "A"], ["C", "B"]]
trace = ["C"]
+++

A corner is made of the two coordinate axes, which are held. An ellipse, 100 long and 60 wide, lies in the corner and touches both:
the x axis at $P$ and the y axis at $Q$. $C$ is its center, $A$ the end of its long axis and $B$ the end of its
short axis, a quarter turn anticlockwise from $A$.

The angle $\varphi$ from the positive x axis to $CA$ is given each frame, and goes once round from 0. The ellipse
stays in the corner, above the one axis and to the right of the other, and slides on both as it turns.
