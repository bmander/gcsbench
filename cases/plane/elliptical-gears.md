+++
title = "Two elliptical gears, rolling on each other"
task = "move"
tags = ["ellipse", "gear", "no slip", "tangent"]
sends = ["t"]
size = 160
frames = 60
exact = "each ellipse is the other's mirror image in the tangent where they touch"
holds = [
  "F1 = [60*cos(t), 60*sin(t)]",
  "dist(F2, O2) = 60",
  "nearest(first, T) = T",
  "nearest(second, T) = T",
  "tangent(first, T) = tangent(second, T)",
  "span(first, curve(first, 2), T) = span(second, curve(second, 2), T)",
]

[let]
t = "rad(300*s - 150)"

[shapes.first]
degree = 2
knots = [0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 4]
weights = [1, 0.70710678118654752, 1, 0.70710678118654752, 1, 0.70710678118654752, 1, 0.70710678118654752, 1]
poles = [
  "F1*(30 - 50)/60", "F1*(30 - 50)/60 - turn90(F1)*40/60",
  "F1/2 - turn90(F1)*40/60", "F1*(30 + 50)/60 - turn90(F1)*40/60",
  "F1*(30 + 50)/60", "F1*(30 + 50)/60 + turn90(F1)*40/60",
  "F1/2 + turn90(F1)*40/60", "F1*(30 - 50)/60 + turn90(F1)*40/60",
  "F1*(30 - 50)/60",
]

[shapes.second]
degree = 2
knots = [0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 4]
weights = [1, 0.70710678118654752, 1, 0.70710678118654752, 1, 0.70710678118654752, 1, 0.70710678118654752, 1]
poles = [
  "O2 + (F2 - O2)*(30 + 50)/60", "O2 + (F2 - O2)*(30 + 50)/60 - turn90(F2 - O2)*40/60",
  "O2 + (F2 - O2)/2 - turn90(F2 - O2)*40/60", "O2 + (F2 - O2)*(30 - 50)/60 - turn90(F2 - O2)*40/60",
  "O2 + (F2 - O2)*(30 - 50)/60", "O2 + (F2 - O2)*(30 - 50)/60 + turn90(F2 - O2)*40/60",
  "O2 + (F2 - O2)/2 + turn90(F2 - O2)*40/60", "O2 + (F2 - O2)*(30 + 50)/60 + turn90(F2 - O2)*40/60",
  "O2 + (F2 - O2)*(30 + 50)/60",
]

[answer]
O1 = [0, 0]
O2 = [100, 0]
F1 = ["60*cos(t)", "60*sin(t)"]
F2 = "2*dot((F1 + O2)/2, unit(O2 - F1))*unit(O2 - F1)"
T = ["1600/(50 - 30*cos(t))", 0]

[draw]
lines = [["O1", "F1"], ["O2", "F2"]]
trace = ["T"]
+++

Two equal elliptical gears turn on fixed shafts and roll on each other without slipping. Their pitch curves are ellipses of
semiaxes 50 and 40, so the foci of each are 60 apart. Each gear turns about one of its foci: the first about $O_1 = (0, 0)$, and the
second about $O_2 = (100, 0)$. The other focus of the first is $F_1$, and of the second, $F_2$.

The two ellipses always touch, from outside, at a point $T$. No slip means that $T$ goes the same length along both. When $F_1$ is
straight toward $O_2$, the point of the first ellipse farthest from $O_1$ touches the point of the second nearest to $O_2$.

The first gear is driven through the angle $t$ of $O_1F_1$ from the x axis, from $-150°$ to $150°$. The second turns the other way, and
far from evenly: its speed goes from a quarter of the first's to four times it. Find $F_1$, $F_2$ and $T$. That the
ellipses touch settles the second gear everywhere but at $t = 0$, halfway, where its own shaft is on the line of the push: there
only the rolling says which way it goes on.
