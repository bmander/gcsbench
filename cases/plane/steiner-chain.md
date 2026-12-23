+++
title = "Six circles rolling between two"
task = "move"
tags = ["circle", "tangent", "over-constrained", "theorem"]
sends = ["t"]
size = 72
frames = 36
exact = "1/r = (13 − 7 cos φ)/120, with φ a sixth of a turn on from one circle to the next"
tex = '\frac{1}{r_n} = \frac{13 - 7\cos\varphi_n}{120},\quad \tan\frac{\theta_n}{2} = \frac43\tan\frac{\varphi_n}{2},\quad \varphi_{n+1} = \varphi_n + 60^\circ'
holds = [
  "O = [0, 0]",
  "Q = [14, 0]",
  "off(C1, [0, 0], [cos(t), sin(t)]) = 0",
  "dist(O, C{i+1}) = 10 + r{i+1}",
  "dist(Q, C{i+1}) = 36 - r{i+1}",
  "dist(C{i+1}, C{(i+1)%6+1}) = r{i+1} + r{(i+1)%6+1}",
]

[repeat]
i = 6

[let]
t = "2*pi*s"
phi = "2*atan2(3*sin(t/2), 4*cos(t/2))"
"f{i+1}" = "phi + {i}*pi/3"
"w{i+1}" = "2*atan2(4*sin(f{i+1}/2), 3*cos(f{i+1}/2))"

[answer]
O = [0, 0]
Q = [14, 0]
"r{i+1}" = "120/(13 - 7*cos(f{i+1}))"
"C{i+1}" = ["(10 + r{i+1})*cos(w{i+1})", "(10 + r{i+1})*sin(w{i+1})"]

[draw]
circles = [["O", 10], ["Q", 36], ["C{i+1}", "r{i+1}"]]
trace = ["C1"]
+++

A circle of radius 10 about $O = (0, 0)$ lies inside one of radius 36 about $Q = (14, 0)$, and both are held.
Six circles stand between them in a ring. Each touches the inner circle from outside and the outer
from inside, and touches the next in the ring, the sixth touching the first. Their centers
$C_1 \ldots C_6$ run anticlockwise, and their radii $r_1 \ldots r_6$ are for the solver to find.

The first center is driven: it stands in the direction $t$ from $O$, in radians, anticlockwise from the
x axis, and $t$ runs from 0 to $2\pi$. The ring goes round, each circle swelling where the gap is wide
and shrinking where it is narrow.

Counted, there are 18 tangencies for 18 numbers, and nothing should move. Steiner's porism says it does:
between these two circles a ring of six closes from wherever it is begun, so one tangency always
follows from the others. A solver has to see that from the numbers, since no two statements repeat.
