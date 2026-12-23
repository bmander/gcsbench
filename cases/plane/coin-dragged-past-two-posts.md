+++
title = "A coin dragged through two posts that stand in its way"
task = "drag"
drag = "P"
tags = ["limit", "contact", "distance"]
sends = ["px", "py"]
size = 100
frames = 64
exact = "the allowed place nearest to the pointer: on one circle of radius 25, in the notch between the two, or on the other"
holds = [
  "dist(P, [0, 0]) >= 25",
  "dist(P, [30, 0]) >= 25",
]

[let]
px = "15 - 55*cos(2*pi*s)"
py = "12*sin(2*pi*s)"
p = "[px, py]"
# where the pointer is pushed to by the post it is nearer to, and the notch between the two
post = "[pick(15 - px, 0, 30), 0]"
pushed = "post + 25*unit(p - post)"
notch = "[15, 20*pick(py, 1, -1)]"

[answer]
P = "pick(len(p - post) - 25, p, pick((x(pushed) - 15)*(px - 15), pushed, notch))"

[draw]
circles = [[[0, 0], 18], [[30, 0], 18], ["P", 7]]
trace = ["P"]
+++

Two round posts of radius 18 stand at $(0, 0)$ and $(30, 0)$, and do not move. A coin of radius 7 lies on the table with them. It may
touch either post, and may not overlap them: its center $P$ is never nearer than 25 to the center of a post. The posts overlap, so the
coin cannot go between them.

The coin is dragged by its center. The pointer starts at $(-40, 0)$, well clear of the posts, goes past them to $(70, 0)$ and
comes back, along an ellipse that is 24 high and runs right through both posts: above their centers on the way out, and below them on the way
back. Each frame gives its place, $(p_x, p_y)$.

Where the pointer is somewhere the coin may be, the coin is there. Everywhere else it is as near the pointer as it can be. So it slides round
the first post as the pointer goes through it, waits in the notch between the two where it touches both, and goes on
round the second.
