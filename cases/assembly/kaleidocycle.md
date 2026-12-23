+++
title = "A kaleidocycle, rolled almost to its dead points"
task = "move"
tags = ["linkage", "revolute", "over-constrained", "theorem", "near-singular"]
sends = ["t"]
size = 30
frames = 48
exact = "tan f tan g = −1/2, f and g the slopes of neighboring hinges"
holds = [
  "at(link1, 0, 0, 0) = [0, 0, 0]",
  "along(link1, 1, 0, 0) = [1, 0, 0]",
  "along(link1, 0, 0, 1) = [0, 0, 1]",
  "at(link{i+2}, 0, 0, 0) = at(link{i+1}, 10, 0, 0)",
  "along(link{i+2}, 0, 0, 1) = along(link{i+1}, 0, {2*(i%2)-1}, 0)",
  "at(link6, 10, 0, 0) = at(link1, 0, 0, 0)",
  "along(link6, 0, 1, 0) = along(link1, 0, 0, 1)",
  "along(link2, 1, 0, 0) = along(link1, cos(t), 0, sin(t))",
]

[repeat]
i = 5

[let]
f = "rad(90 + 80*sin(2*pi*s))"
g = "atan2(-cos(f), 2*sin(f))"
near = "20/sqrt(3)*(sin(f)*cos(g)/2 - cos(f)*sin(g))"
far = "near/2 + 5*sqrt(3)*sin(f)*cos(g)"
up = "5*sqrt(3)*cos(f)*cos(g)"
"way{i+1}" = "[cos({i}*pi/3), sin({i}*pi/3), 0]"
way6 = "[cos(5*pi/3), sin(5*pi/3), 0]"
"p{i+1}" = "way{i+1}*({1-i%2}*far + {i%2}*near) + [0, 0, {i%2}*up]"
p6 = "way6*near + [0, 0, up]"
p7 = "p1"
"d{i+1}" = "way{i+1}*({1-i%2}*cos(f) + {i%2}*cos(g)) + [0, 0, {1-i%2}*sin(f) + {i%2}*sin(g)]"
d6 = "way6*cos(g) + [0, 0, sin(g)]"
X = "(p2 - p1)/10"
Z = "d1"
Y = "cross(Z, X)"
"o{i+2}" = "[dot(p{i+2} - p1, X), dot(p{i+2} - p1, Y), dot(p{i+2} - p1, Z)]"
"z{i+2}" = "[dot(d{i+2}, X), dot(d{i+2}, Y), dot(d{i+2}, Z)]"
"x{i+2}" = "[dot(p{i+3} - p{i+2}, X), dot(p{i+3} - p{i+2}, Y), dot(p{i+3} - p{i+2}, Z)]/10"
t = "atan2(z(x2), x(x2))"

[answer]
link1 = "frame([0, 0, 0], [1, 0, 0], [0, 1, 0])"
"link{i+2}" = "frame(o{i+2}, x{i+2}, cross(z{i+2}, x{i+2}))"

[parts]
"link{i+1}" = [{ box = [0, -0.5, -0.5, 10, 0.5, 0.5] }, { cylinder = [0, 0, -4, 0, 0, 4, 0.8] }]
link6 = [{ box = [0, -0.5, -0.5, 10, 0.5, 0.5] }, { cylinder = [0, 0, -4, 0, 0, 4, 0.8] }]

[draw]
trace = [["link3", 10, 0, 0], ["link4", 10, 0, 0]]
+++

A ring of six equal links and six hinges, the bones of the paper toy that turns inside out for ever.

Each **link** is 10 long. Its near hinge is at its own origin, about its own z axis, and its far one at
$(10, 0, 0)$, square to the first: about the direction $(0, -1, 0)$ in link$_1$, link$_3$ and link$_5$, and
$(0, 1, 0)$ in link$_2$, link$_4$ and link$_6$. The far hinge of each link is the near hinge of the next, and
link$_6$'s is link$_1$'s. A hinge holds the two parts along its axis too, and the directions given agree in sense.

link$_1$ is held, its own frame on the world's. The hinge between it and link$_2$ is driven: link$_2$'s own x axis
is at $(\cos t, 0, \sin t)$ in link$_1$'s frame, with $t$ in radians. It starts at 0, goes to 117°, back through 0
to −117° and home. The ring rolls inward through its middle one way, and then the other.

At 120° the ring comes to a dead point, where it could go on rolling as the angle turns back. The angle stops
short of that, so the ring goes back the way it came.

Counted, five moving links and six hinges have $30 - 30 = 0$ freedoms, and with the angle driven the figure has
one statement too many. The ring turns all the same, because its links are equal and their twists take turns.
