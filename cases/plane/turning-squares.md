+++
title = "A hundred squares, hinged at their corners"
task = "move"
tags = ["distance", "mechanism", "large", "over-constrained"]
sends = ["w"]
size = 150
frames = 8
exact = "every square turned by one angle, its neighbors by the opposite one"
tex = "\\cos\\psi = \\frac{w}{20\\sqrt 2}"
holds = [
  "A0 = [0, 0]",
  "y(A2) = 0",
  "dist(A0, A2) = w",
  "dist(A{j+(j-j%10)/10}, B{j+10}) = 10",
  "dist(B{j+10}, A{j+(j-j%10)/10+1}) = 10",
  "dist(A{j+(j-j%10)/10+1}, B{j}) = 10",
  "dist(B{j}, A{j+(j-j%10)/10}) = 10",
  "dist(A{j+(j-j%10)/10}, A{j+(j-j%10)/10+1}) = sqrt(200)",
]

[repeat]
i = 110
j = 100

[let]
w = "21.7 + 6.3*s"
wide = "w/2"
lean = "sqrt(50 - wide**2/4)"

[answer]
"A{i}" = "[{i%11}*wide, {(i-i%11)/11}*wide + lean - (-1)**{i%11 + (i-i%11)/11}*lean]"
"B{i}" = "[{i%10}*wide + wide/2 + (-1)**{i%10 + (i-i%10)/10}*lean, {(i-i%10)/10}*wide - wide/2 + lean]"

[draw]
lines = [["A{j+(j-j%10)/10}", "B{j+10}"], ["B{j+10}", "A{j+(j-j%10)/10+1}"], ["A{j+(j-j%10)/10+1}", "B{j}"], ["B{j}", "A{j+(j-j%10)/10}"]]
trace = ["B109"]
+++

A sheet of a hundred equal squares, ten by ten, each with sides of 10. Neighbors are hinged to one another at a shared corner. When
the squares turn, one way and the other by turns like a chessboard, the whole sheet opens in both directions at once.

There are 220 corners. $A_{11r + c}$, for $c$ from 0 to 10 and $r$ from 0 to 9, is the corner on the left of the
square in column $c$ of row $r$, and on the right of the one in column $c - 1$. $B_{10r + c}$, for $c$ from 0 to 9 and $r$ from 0
to 10, is the corner at the bottom of the square in column $c$ of row $r$, and at the top of the one in row
$r - 1$. So the square in column $c$ of row $r$ has the corners $A_{11r+c}$, $B_{10r+c+10}$, $A_{11r+c+1}$ and $B_{10r+c}$, clockwise from the left.

$A_0$ is held at the origin, and $A_2$ is on the x axis, to the right. The distance $w$ between them is driven, from 21.7 to 28.
Counting says that the sheet cannot move: 100 squares have 300 freedoms and their 180 hinges take away 360. It moves all the same.
