+++
title = "A Geneva wheel, turned a quarter at a time"
task = "move"
tags = ["mechanism", "contact", "intermittent"]
sends = ["t"]
size = 120
frames = 96
exact = "the slot points at the pin while the pin is in it, and the wheel rests while it is not"
tex = "\\psi = -\\tfrac{\\pi}{4} - \\operatorname{atan2}(r\\sin t,\\ 60 - r\\cos t)"
holds = [
  "at(driver, 0, 0, 0) = [0, 0, 0]",
  "along(driver, 0, 0, 1) = [0, 0, 1]",
  "along(driver, 1, 0, 0) = [cos(t), sin(t), 0]",
  "at(wheel, 0, 0, 0) = [60, 0, 0]",
  "along(wheel, 0, 0, 1) = [0, 0, 1]",
  "abs(x(into(wheel, held))) = abs(y(into(wheel, held)))",
]

[let]
t = "-pi + 4*pi*s"
r = "30*sqrt(2)"
# how many times the pin has come round, and how far it is from its nearest to the wheel
turns = "((t + pi) - (t + pi)%(2*pi))/(2*pi)"
u = "min(pi/4, max(-pi/4, t - 2*pi*turns))"
# where the pin is while it is in a slot, and otherwise where it went in or came out
held = "[r*cos(u), r*sin(u), 0]"

[answer]
driver = "frame([0, 0, 0], [cos(t), sin(t), 0], [-sin(t), cos(t), 0])"
wheel = "frame([60, 0, 0], turn([1, 0, 0], [0, 0, 1], -pi*turns/2 - pi/4 - atan2(r*sin(u), 60 - r*cos(u))), turn([0, 1, 0], [0, 0, 1], -pi*turns/2 - pi/4 - atan2(r*sin(u), 60 - r*cos(u))))"

[parts]
driver = [{ cylinder = [0, 0, -6, 0, 0, -2, 47] }, { cylinder = [42.42640687119285, 0, -2, 42.42640687119285, 0, 4, 3] }]
wheel = [{ box = [-17, -17, 0, 17, 17, 3] }, { box = [17, -8.5, 0, 42, 8.5, 3] }, { box = [-42, -8.5, 0, -17, 8.5, 3] }, { box = [-8.5, 17, 0, 8.5, 42, 3] }, { box = [-8.5, -42, 0, 8.5, -17, 3] }]
+++

A Geneva drive turns steady motion into steps, as in a film projector. Both its parts turn in the plane $z = 0$, about
the z axes of their own frames.

- The **driver** turns about the origin. It carries a round pin, whose center is at $(30\sqrt2, 0)$ in its own frame, and turns with the angle $t$ of its x axis from the world's.
- The **wheel** turns about $(60, 0)$. It has four straight slots, open at the rim, which run in toward its center along the diagonals of its own frame. Each is
  as wide as the pin, and is cut deep enough for it.

The pin runs into a slot when the driver is at $-45°$, going straight along it, turns the wheel through a quarter turn, and comes out
of it again at $45°$. For the other three quarters of each turn the pin is clear of the wheel, and a disc on the driver, which fits the hollows in the
wheel's rim, keeps the wheel from moving.

At the start $t = -180°$, and the wheel stands square to the world. The driver goes round twice, anticlockwise, and each frame gives
$t$, from $-\pi$ to $3\pi$. Find where the driver and the wheel stand.

What holds the wheel changes four times as the driver goes round twice, and the slot the pin goes into is a different one each time.
Which part of the driver has hold of the wheel, and in which slot the pin is, is for the solver to find from the shapes of the two.
