+++
title = "Twelve points on a sphere, as far apart as they can be"
task = "solve"
tags = ["greatest", "limit", "sphere", "distance"]
size = 100
exact = "the corners of an icosahedron, each 63.435° from its five nearest"
tex = "d = \\frac{50}{\\sin 72^\\circ} \\approx 52.573"
holds = [
  "P0 = [0, 0, 50]",
  "y(P1) = 0",
  "len(P{i+1}) = 50",
  "d = 50/sin(2*pi/5)",
  "dist(P0, P{j+1}) >= d",
  "dist(P1, P{k+2}) >= d",
  "dist(P2, P{l+3}) >= d",
  "dist(P3, P{m+4}) >= d",
  "dist(P4, P{n+5}) >= d",
  "dist(P5, P{o+6}) >= d",
  "dist(P6, P{q+7}) >= d",
  "dist(P7, P{r+8}) >= d",
  "dist(P8, P{t+9}) >= d",
  "dist(P9, P{u+10}) >= d",
  "dist(P10, P11) >= d",
]

[repeat]
i = 11
j = 11
k = 10
l = 9
m = 8
n = 7
o = 6
q = 5
r = 4
t = 3
u = 2
v = 5

[let]
high = "50/sqrt(5)"
wide = "100/sqrt(5)"

[start]
d = 30
P0 = [0, 0, 50]
"P{v+1}" = "50*unit([wide*cos(rad(72*{v})) + 11*sin(5*{v} + 1)*pick({v} - 1, 1, 0), wide*sin(rad(72*{v})) + 11*cos(3*{v})*pick({v} - 1, 1, 0), high + 11*sin(7*{v} + 2)])"
"P{v+6}" = "50*unit([wide*cos(rad(72*{v} + 36)) + 11*cos(4*{v} + 2), wide*sin(rad(72*{v} + 36)) + 11*sin(6*{v} + 1), 11*cos(5*{v}) - high])"
P11 = "50*unit([12, -9, -48])"

[answer]
d = "50/sin(2*pi/5)"
P0 = [0, 0, 50]
"P{v+1}" = "[wide*cos(rad(72*{v})), wide*sin(rad(72*{v})), high]"
"P{v+6}" = "[wide*cos(rad(72*{v} + 36)), wide*sin(rad(72*{v} + 36)), -high]"
P11 = [0, 0, -50]

[draw]
still = [{ ring = [0, 0, 0, 0, 0, 1, 50, 0.2] }]
lines = [["P0", "P{v+1}"], ["P11", "P{v+6}"], ["P{v+1}", "P{v+6}"], ["P{v+1}", "P{(v+1)%5+1}"], ["P{v+6}", "P{(v+1)%5+6}"], ["P{v+6}", "P{(v+1)%5+1}"]]
+++

Twelve points, $P_0$ to $P_{11}$, are on a sphere of radius 50 about the origin. $P_0$ is held at the top, $(0, 0, 50)$, and $P_1$ stays in the plane $y = 0$, on the
side of positive x.

Let $d$ be the shortest of the sixty-six distances between two of them, straight through the sphere. Place the points so that $d$ is as great as it can be,
and find it.

The start is a rough guess, with every point nearer to its own place than to any other's.

Which of the distances come out equal to $d$, and which are longer, is not said. That is for the solver to find, as it goes: at the best place many of them
hold it back at once.
