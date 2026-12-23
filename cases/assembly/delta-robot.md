+++
title = "A delta robot, driven by its three motors"
task = "move"
tags = ["parallel robot", "revolute", "distance"]
sends = ["t1", "t2", "t3"]
size = 40
frames = 40
exact = "the platform level, where three spheres of radius 20 meet"
holds = [
  "at(arm{i+1}, 0, 0, 0) = [10*cos({i}*2*pi/3), 10*sin({i}*2*pi/3), 0]",
  "along(arm{i+1}, 0, 1, 0) = [-sin({i}*2*pi/3), cos({i}*2*pi/3), 0]",
  "along(arm{i+1}, 1, 0, 0) = [cos({i}*2*pi/3)*cos(t{i+1}), sin({i}*2*pi/3)*cos(t{i+1}), -sin(t{i+1})]",
  "dist(at(arm{i+1}, 8, 2, 0), at(platform, 4*cos({i}*2*pi/3) - 2*sin({i}*2*pi/3), 4*sin({i}*2*pi/3) + 2*cos({i}*2*pi/3), 0)) = 20",
  "dist(at(arm{i+1}, 8, -2, 0), at(platform, 4*cos({i}*2*pi/3) + 2*sin({i}*2*pi/3), 4*sin({i}*2*pi/3) - 2*cos({i}*2*pi/3), 0)) = 20",
]

[repeat]
i = 3

[let]
t1 = "0.3 + 0.7*sin(2*pi*s)"
t2 = "0.3 + 0.7*sin(4*pi*s)"
t3 = "0.3 - 0.7*sin(2*pi*s)"
"way{i+1}" = "[cos({i}*2*pi/3), sin({i}*2*pi/3), 0]"
"elbow{i+1}" = "way{i+1}*(6 + 8*cos(t{i+1})) + [0, 0, -8*sin(t{i+1})]"

[answer]
"arm{i+1}" = "frame(way{i+1}*10, way{i+1}*cos(t{i+1}) + [0, 0, -sin(t{i+1})], [-sin({i}*2*pi/3), cos({i}*2*pi/3), 0])"
platform = "frame(summit(elbow1, elbow3, elbow2, 20, 20, 20), [1, 0, 0], [0, 1, 0])"

[parts]
"arm{i+1}" = [{ box = [0, -0.5, -0.5, 8, 0.5, 0.5] }, { cylinder = [8, -2, 0, 8, 2, 0, 0.6] }, { cylinder = [0, -1.5, 0, 0, 1.5, 0, 1] }]
platform = [{ cylinder = [0, 0, -0.5, 0, 0, 0.5, 4.5] }, { cylinder = [0, 0, -3, 0, 0, 0, 0.8] }]

[draw]
lines = [[["arm1", 8, 2, 0], ["platform", 4, 2, 0]], [["arm1", 8, -2, 0], ["platform", 4, -2, 0]], [["arm2", 8, 2, 0], ["platform", -3.7320508, 2.4641016, 0]], [["arm2", 8, -2, 0], ["platform", -0.2679492, 4.4641016, 0]], [["arm3", 8, 2, 0], ["platform", -0.2679492, -4.4641016, 0]], [["arm3", 8, -2, 0], ["platform", -3.7320508, -2.4641016, 0]]]
floor = [[-12, -12, 0, 24, 0, 0, 0, 24, 0]]
trace = [["platform", 0, 0, 0]]
+++

A delta robot, the kind that picks things off a belt. Three arms hang from a base in the plane $z = 0$, at the
angles $\beta =$ 0°, 120° and 240° round the z axis, and carry a platform below by three pairs of rods.

- Each **arm** has its own origin on its motor's shaft, 10 from the z axis at the angle $\beta$. The shaft is
  along the arm's own y axis, which points anticlockwise round the base. The arm's own x axis points outward
  and is turned down from level by the motor's angle: $t_1$ for the arm at 0°, $t_2$ at 120° and $t_3$ at 240°,
  in radians. The arm ends in a crossbar, from $(8, -2, 0)$ to $(8, 2, 0)$ in its own frame.
- The **platform** has three places for the rods in the plane $z = 0$ of its own frame, each 4 from its
  origin at the same angles $\beta$, with a ball 2 to either side of it, square to that way.
- The two **rods** of a pair, each 20 long, join the ends of the crossbar to the two balls at the same angle:
  the end at $y = 2$ to the ball on the anticlockwise side. They are not parts here: a rod is the
  distance it keeps.

The three motors turn, and the platform goes where they put it. It hangs below the arms, and because
each pair of rods makes a parallelogram it stays level and never turns.
