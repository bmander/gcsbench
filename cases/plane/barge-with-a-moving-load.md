+++
title = "A barge that heels as its load is moved"
task = "move"
tags = ["area", "center of mass", "equilibrium"]
sends = ["c"]
size = 100
frames = 32
exact = "the wall-sided formula of naval architecture, asked backwards: the load's place for a given heel"
tex = "\\tfrac{c}{5} = \\tan\\theta\\,\\Bigl(\\tfrac{a^2}{3d} + \\tfrac{d}{2} - g + \\tfrac{a^2}{6d}\\tan^2\\theta\\Bigr)"
holds = [
  "x(K) = 0",
  "dist(K, D) = 40",
  "y(U) = 0",
  "y(V) = 0",
  "dot(U - K, turn90(K - D))/40 = 40",
  "dot(V - K, turn90(K - D))/40 = -40",
  "(dot(U - K, D - K) + dot(V - K, D - K))/80 = 20",
  "0.8*x(K + 0.375*(D - K)) + 0.2*x(D + c*turn90(K - D)/40) = x(K + (40/3)*(dot(U - V, D - K)/dot(U + V - 2*K, D - K))*turn90(K - D)/40 + (dot(U - K, D - K)**2 + dot(U - K, D - K)*dot(V - K, D - K) + dot(V - K, D - K)**2)/(3*dot(U + V - 2*K, D - K))*(D - K)/1600)",
]

[let]
heel = "0.42*sin(2*pi*s)"
c = "5*heel*(1600/60 + 10 - 20 + 1600*heel**2/120)"
ex = "[1, -heel]/sqrt(1 + heel**2)"
ey = "[heel, 1]/sqrt(1 + heel**2)"

[answer]
K = "[0, -20/sqrt(1 + heel**2)]"
D = "K + 40*ey"
U = "K + 40*ex + (20 + 40*heel)*ey"
V = "K - 40*ex + (20 - 40*heel)*ey"

[shapes.hull]
degree = 1
poles = ["K + turn90(K - D)", "D + turn90(K - D)", "D - turn90(K - D)", "K - turn90(K - D)", "K + turn90(K - D)"]

[draw]
lines = [[[-70, 0], [70, 0]], ["K", "D"], ["U", "V"]]
trace = ["D"]
+++

A barge floats in still water, whose surface is the x axis. Seen end on it is a box, 80 wide and 40 deep: $K$ is the middle of its bottom and $D$ is the
middle of its deck.

- The barge and its load weigh as much as the water they push aside. The part of the box
  under water has an area of 1600, half of the whole.
- The load is a fifth of the whole weight, and stands on the deck, at a distance $c$ from $D$, to starboard (the right) where $c$ is
  positive. The other four fifths are the barge's own, and act at a point 15 above $K$ on the way to $D$.
- The barge floats at rest: the center of mass of barge and load together is straight above, or straight below, the center of the area under water.

$U$ is where the water's surface meets the starboard side, and $V$ where it meets the other. $K$ is kept on the y axis: the barge does not drift. At the start the load is in the
middle and the barge is upright. The load is winched to starboard, back, to port and back again, and each frame gives $c$. Find $K$, $D$, $U$ and $V$.

The deck stays out of the water and the bottom stays in it.
