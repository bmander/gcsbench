+++
title = "A saw blade of six teeth, dragged by one of them"
task = "drag"
drag = "T0"
tags = ["pattern", "distance"]
sends = ["px", "py"]
size = 60
frames = 48
exact = "each tooth the one before it, turned by 60°"
holds = [
  "T{i+1} = 0.5*T{i} + sqrt(3)/2*turn90(T{i})",
  "dist(N{j}, T{j}) = 18",
  "dist(N{j}, T{(j+1)%6}) = 30",
]

[repeat]
i = 5
j = 6

[let]
reach = "36 + 9*sin(4*pi*s)"
way = "1.6*sin(2*pi*s)"
px = "reach*cos(way)"
py = "reach*sin(way)"

[answer]
T0 = ["px", "py"]
"T{i+1}" = "0.5*T{i} + sqrt(3)/2*turn90(T{i})"
"N{j}" = "apex(T{j}, T{(j+1)%6}, 18, 30)"

[draw]
lines = [["T{j}", "N{j}"], ["N{j}", "T{(j+1)%6}"]]
trace = ["T0"]
+++

The outline of a circular saw blade has six tips, $T_0, T_1, \ldots, T_5$, and six notches, $N_0, N_1, \ldots, N_5$. The tips are a
circular pattern about the origin: each is the one before it, turned anticlockwise by 60°. Notch $N_i$ is 18 from
the tip $T_i$ and 30 from the next tip, $T_{i+1}$ (from $T_0$, for $N_5$), on the inside of the blade.

The tip $T_0$ starts at $(36, 0)$ and is dragged by a pointer. Each frame gives the pointer's place, $(p_x, p_y)$. The whole blade
turns with it, and grows and shrinks with it, between 27 and 45 from the center to a tip.
