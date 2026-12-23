+++
title = "A butterfly, dragged by the tip of a wing"
task = "drag"
drag = "A"
tags = ["symmetry", "distance"]
sends = ["px", "py"]
size = 100
frames = 48
exact = "three triangles, and two reflections in the line OM"
holds = [
  "len(M) = 40",
  "dist(M, A) = 30",
  "len(C) = 32",
  "dist(A, C) = 28",
  "B = 2*dot(M, A)/dot(M, M)*M - A",
  "D = 2*dot(M, C)/dot(M, M)*M - C",
]

[let]
reach = "44 + 8*sin(4*pi*s)"
way = "rad(20) + rad(80)*sin(2*pi*s)"
px = "reach*cos(way)"
py = "reach*sin(way)"

[answer]
O = [0, 0]
A = ["px", "py"]
M = "apex(O, A, 40, 30)"
C = "apex(A, O, 28, 32)"
B = "2*dot(M, A)/dot(M, M)*M - A"
D = "2*dot(M, C)/dot(M, M)*M - C"

[draw]
lines = [["O", "M"], ["M", "A"], ["A", "C"], ["C", "O"], ["M", "B"], ["B", "D"], ["D", "O"]]
trace = ["A", "B"]
+++

A butterfly has its tail at the origin $O$, which is held, and its head at $M$, 40 from $O$. The body, the line $OM$, may turn about
$O$ and is what the figure is symmetric about.

The right wing has its tip at $A$, 30 from $M$, and a lower corner at $C$, 32 from $O$ and 28 from $A$, on the far side of the line
$OA$ from $M$. The left wing is its mirror image in $OM$: $B$ is the image of $A$, and $D$ of $C$.

The tip $A$ starts 44 from $O$, at 20° above the x axis, with $M$ to the left of the way from $O$ to $A$. It is dragged by a
pointer: each frame gives the pointer's place, $(p_x, p_y)$. The body turns to follow and the wings open and close, and the line
of symmetry moves in every frame.
