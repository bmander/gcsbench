+++
title = "A belt round three pulleys, one made larger"
task = "edit"
tags = ["tangent", "arc", "radius"]
sends = ["r"]
size = 90
exact = "each run touches its two circles on their right, going round"
holds = [
  "O = [0, 0]",
  "P = [60, 0]",
  "Q = [30, 45]",
  "dist(O, A) = 10",
  "dist(P, B) = r",
  "dist(P, C) = r",
  "dist(Q, D) = 6",
  "dist(Q, E) = 6",
  "dist(O, F) = 10",
  "off(O, A, B) = 10",
  "off(P, A, B) = r",
  "off(P, C, D) = r",
  "off(Q, C, D) = 6",
  "off(Q, E, F) = 6",
  "off(O, E, F) = 10",
]

[let]
r = "6 + 24*s"
c1 = "(10 - r)/60"
c2 = "(r - 6)/len([-30, 45])"
c3 = "(6 - 10)/len([-30, -45])"
n1 = "[1, 0]*c1 + [0, -1]*sqrt(1 - c1**2)"
n2 = "unit([-30, 45])*c2 + unit([45, 30])*sqrt(1 - c2**2)"
n3 = "unit([-30, -45])*c3 + unit([-45, 30])*sqrt(1 - c3**2)"

[answer]
O = [0, 0]
P = [60, 0]
Q = [30, 45]
A = "O + n1*10"
B = "P + n1*r"
C = "P + n2*r"
D = "Q + n2*6"
E = "Q + n3*6"
F = "O + n3*10"

[draw]
lines = [["A", "B"], ["C", "D"], ["E", "F"]]
circles = [["O", 10], ["P", "r"], ["Q", 6]]
+++

A belt runs round the outside of three pulleys whose centers are held: $O = (0, 0)$ with a radius of 10,
$P = (60, 0)$ with the radius $r$, and $Q = (30, 45)$ with a radius of 6.

Going round anticlockwise, the belt runs straight from $A$ on the first pulley to $B$ on the second, from
$C$ on the second to $D$ on the third, and from $E$ on the third to $F$ on the first. Between them it follows
the pulleys: an arc about $P$ from $B$ to $C$, one about $Q$ from $D$ to $E$, and one about $O$ from $F$ to $A$.
Each arc runs into the straight runs at its ends without a kink.

The radius $r$ is then changed from 6 to 30. The belt never crosses itself: all three pulleys stay to its
left.
