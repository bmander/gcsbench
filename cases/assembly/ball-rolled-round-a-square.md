+++
title = "A ball rolled round a square, which comes home turned"
task = "move"
tags = ["rolling", "no slip", "contact"]
sends = ["px", "py"]
size = 40
frames = 48
exact = "a quarter turn along each side, about four axes in turn: together a third of a turn, about a diagonal"
holds = [
  "at(ball, 0, 0, 0) = [px, py, 10]",
]

[let]
side = "5*pi"
a = "min(1, 4*s)"
b = "max(0, min(1, 4*s - 1))"
c = "max(0, min(1, 4*s - 2))"
d = "max(0, 4*s - 3)"
px = "side*(a - c)"
py = "side*(b - d)"

[answer]
ball = "frame([px, py, 10], turn(turn(turn(turn([1, 0, 0], [0, 1, 0], a*pi/2), [-1, 0, 0], b*pi/2), [0, -1, 0], c*pi/2), [1, 0, 0], d*pi/2), turn(turn(turn(turn([0, 1, 0], [0, 1, 0], a*pi/2), [-1, 0, 0], b*pi/2), [0, -1, 0], c*pi/2), [1, 0, 0], d*pi/2))"

[parts]
ball = [{ ball = [0, 0, 0, 10] }, { cylinder = [-10.6, 0, 0, 10.6, 0, 0, 1.2] }, { cylinder = [0, -10.6, 0, 0, 10.6, 0, 2] }, { cylinder = [0, 0, -10.6, 0, 0, 10.6, 3] }]

[draw]
trace = [["ball", 0, 0, 0]]
floor = [[-15, -15, 0, 46, 0, 0, 0, 46, 0]]
+++

A ball of radius 10 lies on the floor, $z = 0$, with its center at $(0, 0, 10)$, its own origin there and its own axes along the world's.

It is rolled round a square whose sides are $5\pi$ long, a quarter of the way round the ball. Its center goes from $(0, 0)$ on the plan to
$(5\pi, 0)$, then to $(5\pi, 5\pi)$, then to $(0, 5\pi)$, and home. Each frame gives where its center is on the plan, $(p_x, p_y)$. From one frame to
the next the center goes in a straight line, and the four corners are frames.

The ball does not slip on the floor, and does not spin on the spot: at every moment it turns about a level axis, through the point where it touches the
floor, square to the way it is going.

Find where the ball stands. When its center comes home the ball is not as it was: it has turned a third of a turn. So where it stands is not settled
by where its center is, only by the way it came.
