+++
title = "A platform on six legs"
task = "move"
tags = ["linkage", "distance", "parallel-robot"]
sends = ["l1", "l2", "l3", "l4", "l5", "l6"]
size = 24
frames = 36
exact = "the leg lengths are taken from the platform's stated motion"
holds = [
  "A = [10, 0, 0]",
  "B = [-5, 5*sqrt(3), 0]",
  "C = [-5, -5*sqrt(3), 0]",
  "dist(P, Q) = 6*sqrt(3)",
  "dist(Q, R) = 6*sqrt(3)",
  "dist(R, P) = 6*sqrt(3)",
  "dist(A, P) = l1",
  "dist(B, P) = l2",
  "dist(B, Q) = l3",
  "dist(C, Q) = l4",
  "dist(C, R) = l5",
  "dist(A, R) = l6",
]

[let]
yaw = "rad(20)*sin(2*pi*s)"
tilt = "rad(15)*sin(4*pi*s)"
O = ["2*sin(2*pi*s)", "1 - cos(2*pi*s)", "9 + 2*sin(2*pi*s)"]
X = "turn(turn([1, 0, 0], [0, 0, 1], yaw), [1, 0, 0], tilt)"
Y = "turn(turn([0, 1, 0], [0, 0, 1], yaw), [1, 0, 0], tilt)"
P = "O + 3*X + 3*sqrt(3)*Y"
Q = "O - 6*X"
R = "O + 3*X - 3*sqrt(3)*Y"
l1 = "dist([10, 0, 0], P)"
l2 = "dist([-5, 5*sqrt(3), 0], P)"
l3 = "dist([-5, 5*sqrt(3), 0], Q)"
l4 = "dist([-5, -5*sqrt(3), 0], Q)"
l5 = "dist([-5, -5*sqrt(3), 0], R)"
l6 = "dist([10, 0, 0], R)"

[answer]
A = [10, 0, 0]
B = [-5, "5*sqrt(3)", 0]
C = [-5, "-5*sqrt(3)", 0]
P = "O + 3*X + 3*sqrt(3)*Y"
Q = "O - 6*X"
R = "O + 3*X - 3*sqrt(3)*Y"

[draw]
lines = [["A", "B"], ["B", "C"], ["C", "A"], ["P", "Q"], ["Q", "R"], ["R", "P"], ["A", "P"], ["B", "P"], ["B", "Q"], ["C", "Q"], ["C", "R"], ["A", "R"]]
trace = ["P", "Q", "R"]
+++

A Stewart platform in its simplest form, an octahedron. The base $ABC$ is held on the floor:
$A = (10, 0, 0)$, $B = (-5, 5\sqrt3, 0)$, $C = (-5, -5\sqrt3, 0)$. The platform $PQR$ is a rigid triangle
of side $6\sqrt3$. Six legs join them, and their lengths are what is driven:
$AP = l_1$, $BP = l_2$, $BQ = l_3$, $CQ = l_4$, $CR = l_5$ and $AR = l_6$.

The platform starts level, 9 above the base, and each frame gives the six lengths. The answer is
where the platform then stands, followed from its start without a jump. Up to sixteen
positions of the platform share one set of leg lengths; the mirror image below the floor always
does.

<details>
<summary>Derivation</summary>

The lengths are worked out from a motion, so the motion is the answer. The platform's center is
$O = (2\sin 2\pi s,\ 1 - \cos 2\pi s,\ 9 + 2\sin 2\pi s)$. Its axes are the x and y axes turned first by
$20°\sin 2\pi s$ about the z axis and then by $15°\sin 4\pi s$ about the x axis. In them,
$P = O + 3X + 3\sqrt3\,Y$, $Q = O - 6X$ and $R = O + 3X - 3\sqrt3\,Y$, 6 from the center each.

</details>
