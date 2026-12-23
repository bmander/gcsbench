+++
title = "The longest ladder that goes round a corner"
task = "solve"
tags = ["least", "point on line", "distance"]
size = 125
exact = "(27^(2/3) + 64^(2/3))^(3/2) = 125"
tex = "\\bigl(27^{2/3} + 64^{2/3}\\bigr)^{3/2} = 125"
holds = [
  "y(A) = 0",
  "x(B) = 0",
  "off([27, 64], A, B) = 0",
  "dot([x(A), y(B)] - [27, 64], unit(B - A)) = 0",
]

[start]
A = [50, 0]
B = [0, 140]

[answer]
A = [75, 0]
B = [0, 100]

[draw]
lines = [["A", "B"], [[0, 0], [160, 0]], [[0, 0], [0, 180]], [[27, 64], [160, 64]], [[27, 64], [27, 180]]]
+++

Two corridors meet at a right angle. The outer walls are the lines $y = 0$ and $x = 0$. The inner walls are $y = 64$, for $x$ from 27
on, and $x = 27$, for $y$ from 64 on, and they meet at the corner $K = (27, 64)$.

A ladder is carried round it, flat on the floor and as thin as a line. While it goes round, its end $A$ slides along $y = 0$ and its
end $B$ along $x = 0$, and there must be room for it at the corner at every angle. The longest ladder that will go is therefore as long as the
shortest line $AB$ that has its ends on the two outer walls and passes through $K$.

Find $A$ and $B$ where that line is shortest: the place where the longest ladder is just able to pass.
