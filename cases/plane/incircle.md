+++
title = "The circle inside a triangle"
task = "solve"
tags = ["tangent", "circle"]
size = 15
exact = "r = 2·Area / perimeter = 168/42 = 4, centre (6, 4)"
holds = [
  "A = [0, 0]",
  "B = [14, 0]",
  "C = [5, 12]",
  "off(I, A, B) = r",
  "off(I, B, C) = r",
  "off(I, C, A) = r",
]

[start]
A = [0, 0]
B = [14, 0]
C = [5, 12]
I = [8, 3]
r = 1

[answer]
A = [0, 0]
B = [14, 0]
C = [5, 12]
I = [6, 4]
r = 4

[draw]
lines = [["A", "B"], ["B", "C"], ["C", "A"]]
circles = [["I", "r"]]
+++

The triangle with corners $A = (0, 0)$, $B = (14, 0)$ and $C = (5, 12)$ is held fast. A circle with
center $I$ and radius $r$ touches all three of its sides from the inside.

The start is a small circle inside the triangle. Four circles touch the three lines the sides lie
on: this one, and three outside the triangle, each beyond one side. Only the one inside is the
answer.
