+++
title = "A ball against a plane, a cylinder, a cone and a ring"
task = "solve"
tags = ["tangent", "sphere", "cylinder", "cone", "torus"]
size = 100
exact = "r = 10, at (20, 15, 10)"
holds = [
  "z(O) = r",
  "off(O, [44, -20, 28], [44, 50, 28]) = 20 + r",
  "0.8*off(O, [-15, 15, 40], [-15, 15, 0]) - 0.6*(40 - z(O)) = r",
  "hypot(dist([x(O), y(O), 0], [20, 55, 0]) - 31, z(O) - 22) = 5 + r",
]

[start]
O = [22, 10, 18]
r = 6

[answer]
O = [20, 15, 10]
r = 10

[draw]
balls = [["O", "r"]]
floor = [[-50, -25, 0, 120, 0, 0, 0, 120, 0]]
still = [
  { cylinder = [44, -20, 28, 44, 50, 28, 20] },
  { cone = [-15, 15, 0, -15, 15, 40, 30] },
  { ring = [20, 55, 22, 20, 55, 23, 31, 5] },
]
+++

Four things are held in space:

- the plane $z = 0$;
- a cylinder of radius 20, whose axis is parallel to the y axis and passes through $(44, 0, 28)$;
- a cone standing on the plane, with its apex at $(-15, 15, 40)$ and its axis upright, of radius 30 at the plane;
- a ring, the torus swept by a circle of radius 5 whose center goes round $(20, 55, 22)$ at a distance of 31, level.

A ball lies on the plane among them, and touches all four from outside. Find its center $O$ and its radius $r$.
