+++
title = "A plate drilled so that it balances on a pin"
task = "solve"
tags = ["center of mass", "area", "circle"]
size = 100
exact = "the hole's area is 6000/21, and its center straight across the middle from the pin"
tex = "r = \\sqrt{\\tfrac{6000}{21\\pi}}"
holds = [
  "y(H) = 20",
  "([300000, 180000] - H*(pi*r**2))/(6000 - pi*r**2) = [49, 30.5]",
]

[start]
H = [80, 20]
r = 6

[answer]
H = [70, 20]
r = "sqrt(6000/(21*pi))"

[draw]
lines = [[[0, 0], [100, 0]], [[100, 0], [100, 60]], [[100, 60], [0, 60]], [[0, 60], [0, 0]]]
circles = [["H", "r"], [[49, 30.5], 1]]
+++

A flat plate of one thickness is a rectangle, 100 by 60, with its corners at $(0, 0)$, $(100, 0)$, $(100, 60)$ and
$(0, 60)$. One round hole is drilled through it. The hole's center $H$ is on the line $y = 20$.

The plate, with the hole gone from it, is to balance on a pin at $(49, 30.5)$: that is its center of mass. Find
where the hole goes, and its radius $r$.
