+++
title = "Circles in the gaps between circles, eight deep"
task = "solve"
tags = ["circle", "tangent", "scale"]
size = 120
exact = "Descartes' circle theorem, whose curvatures here are whole numbers over 60"
tex = "k_{n+4} = 2(k_{n+1} + k_{n+2} + k_{n+3}) - k_n"
holds = [
  "120*(len(P0) + r0)/60 = 120",
  "120*dist(P0, [-30, 0])/(r0 + 30) = 120",
  "120*dist(P0, [30, 0])/(r0 + 30) = 120",
  "120*dist(P1, [-30, 0])/(r1 + 30) = 120",
  "120*dist(P1, [30, 0])/(r1 + 30) = 120",
  "120*dist(P2, [30, 0])/(r2 + 30) = 120",
  "120*dist(P{a}, P{a+1})/(r{a} + r{a+1}) = 120",
  "120*dist(P{b}, P{b+2})/(r{b} + r{b+2}) = 120",
  "120*dist(P{c}, P{c+3})/(r{c} + r{c+3}) = 120",
]

[repeat]
a = 7
b = 6
c = 5
i = 8

[let]
k0 = -1
k1 = 2
k2 = 2
k3 = 3
w0 = [0, 0]
w1 = [-1, 0]
w2 = [1, 0]
w3 = [0, 2]
"k{i+4}" = "2*(k{i+1} + k{i+2} + k{i+3}) - k{i}"
"w{i+4}" = "2*(w{i+1} + w{i+2} + w{i+3}) - w{i}"

[start]
"P{i}" = "60*w{i+3}/k{i+3} + (60/k{i+3})*[0.2, -0.15]"
"r{i}" = "48/k{i+3}"

[answer]
"P{i}" = "60*w{i+3}/k{i+3}"
"r{i}" = "60/k{i+3}"

[draw]
circles = [[[0, 0], 60], [[-30, 0], 30], [[30, 0], 30], ["P{i}", "r{i}"]]
+++

Three circles are held: one of radius 60 about the origin, and two of radius 30 inside it, about $(-30, 0)$ and $(30, 0)$. The
two touch each other at the origin, and both touch the large one from inside.

Eight more are to be found, each by its center and radius, $P_0, r_0$ to $P_7, r_7$. Each fills the gap between the three before
it, and touches all three:

- the first is inside the large circle, above the two held ones, and touches all three of those;
- the second touches both held ones and the first;
- the third touches the held one on the right, the first and the second;
- from the fourth on, each touches the three found just before it.

Every touch is from outside, but for the first circle and the large one round it. The start has each circle about where it goes,
out by a quarter of its own radius and at eight tenths of its size.

Nothing here is hard but the scale. Each circle is about a third the size of the one before, and the last has a radius of 60/7834, less
than a hundredth, in a figure 120 across. Whether two circles touch is judged against the size of those two, so
a solver that stops when it is a millionth of the figure out has not drawn the small ones.
