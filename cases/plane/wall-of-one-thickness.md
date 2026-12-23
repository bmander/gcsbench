+++
title = "A wall of one thickness, made thicker"
task = "edit"
tags = ["offset", "equal distance", "arc"]
sends = ["inside"]
size = 114
exact = "a wall of thickness w leaves 90 - 3w/2 of the bottom run"
holds = [
  "dist(Q0, Q1) = inside",
  "off(Q0, P0, P1) = off(Q0, P6, P0)",
  "off(Q1, P0, P1) = off(Q0, P0, P1)",
  "off(Q1, P1, P2) = off(Q0, P0, P1)",
  "off(Q2, P1, P2) = off(Q0, P0, P1)",
  "off(Q2, P2, P3) = off(Q0, P0, P1)",
  "off(Q3, P2, P3) = off(Q0, P0, P1)",
  "off(Q3, P3, P4) = off(Q0, P0, P1)",
  "off(Q4, P3, P4) = off(Q0, P0, P1)",
  "off(Q4, P4, P5) = off(Q0, P0, P1)",
  "off(Q5, P4, P5) = off(Q0, P0, P1)",
  "off(Q6, P6, P0) = off(Q0, P0, P1)",
  "x(Q5) = x(O)",
  "y(Q6) = y(O)",
  "dist(O, Q5) = dist(O, Q6)",
]

[let]
inside = "84 - 12*s"
w = "(90 - inside)/1.5"

[answer]
P0 = [0, 0]
P1 = [90, 0]
P2 = [114, 32]
P3 = [70, 32]
P4 = [46, 64]
P5 = [24, 64]
P6 = [0, 40]
O = [24, 40]
Q0 = ["w", "w"]
Q1 = ["90 - w/2", "w"]
Q2 = "meet(P1 + w*[-0.8, 0.6], P2 + w*[-0.8, 0.6], P2 - [0, w], P3 - [0, w])"
Q3 = "meet(P2 - [0, w], P3 - [0, w], P3 - w*[0.8, 0.6], P4 - w*[0.8, 0.6])"
Q4 = "meet(P3 - w*[0.8, 0.6], P4 - w*[0.8, 0.6], P4 - [0, w], P5 - [0, w])"
Q5 = [24, "64 - w"]
Q6 = ["w", 40]

[draw]
lines = [["P0", "P1"], ["P1", "P2"], ["P2", "P3"], ["P3", "P4"], ["P4", "P5"], ["P6", "P0"], ["Q0", "Q1"], ["Q1", "Q2"], ["Q2", "Q3"], ["Q3", "Q4"], ["Q4", "Q5"], ["Q6", "Q0"]]
circles = [["O", 24], ["O", "Q5"]]
+++

The outside of a hollow profile is held. Going round it anticlockwise, it runs in straight lines through

$P_0 = (0, 0)$, $P_1 = (90, 0)$, $P_2 = (114, 32)$, $P_3 = (70, 32)$, $P_4 = (46, 64)$ and $P_5 = (24, 64)$,

then round a corner, on an arc of radius 24 about $O = (24, 40)$, to $P_6 = (0, 40)$, and straight back to $P_0$. The corner at
$P_3$ turns inward.

Inside it is a second outline, $Q_0 \ldots Q_6$, which is the first one offset: every line and the arc is as far in from the one
outside it as every other. $Q_i$ is the inner corner at $P_i$, and $Q_5$ and $Q_6$ are the ends of the inner arc, which is about
$O$ as well.

How thick the wall is, is not given. What is given is a dimension of the inside: the length of the bottom run, from $Q_0$ to $Q_1$.
It is 84 at first, and is changed to `inside`, which is 72. Find the inner outline.
