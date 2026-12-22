+++
title = "A block pushed into a corner"
task = "solve"
tags = ["mate", "coincident-planes"]
size = 8
exact = "the block's frame is the corner's"
holds = [
  "along(block, 1, 0, 0) = [1, 0, 0]",
  "along(block, 0, 1, 0) = [0, 1, 0]",
  "along(block, 0, 0, 1) = [0, 0, 1]",
  "at(block, 0, 0, 0) = [0, 0, 0]",
]

[start]
block = "frame([2, 1.5, 1], turn([1, 0, 0], [1, 2, 3], rad(25)), turn([0, 1, 0], [1, 2, 3], rad(25)))"

[answer]
block = "frame([0, 0, 0], [1, 0, 0], [0, 1, 0])"

[parts]
block = [{ box = [0, 0, 0, 6, 4, 3] }]

[draw]
floor = [[0, 0, 0, 8, 0, 0, 0, 6, 0], [0, 0, 0, 8, 0, 0, 0, 0, 5], [0, 0, 0, 0, 6, 0, 0, 0, 5]]
+++

A block 6 by 4 by 3. In its own frame it is $0 \le x \le 6$, $0 \le y \le 4$, $0 \le z \le 3$. It floats,
turned 25° about the direction $(1, 2, 3)$, with its own origin at $(2, 1.5, 1)$.

Three mates bring it into the corner of a floor and two walls, the planes $z = 0$, $y = 0$ and $x = 0$:
its face $z = 0$ lies flush on the floor, its face $y = 0$ against the wall $y = 0$ and its face $x = 0$
against the wall $x = 0$. Each pair of faces lies in one plane, and the block is on the side of
it where all its coordinates are positive.

Each flush mate says that two directions agree as well as that two planes meet, so the three
together say some of it more than once.
