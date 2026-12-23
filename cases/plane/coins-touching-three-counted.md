+++
title = "Every circle that touches three"
task = "diagnose"
tags = ["circle", "tangent", "every solution"]
size = 80
exact = "Apollonius: two circles for each way of splitting the three into inside and outside, up to reversal"

[diagnosis]
solutions = 8

[start]
P = [26, 18]
r = 20
A = [0, 0]
B = [60, 0]
C = [20, 50]

[draw]
circles = [["A", 10], ["B", 15], ["C", 12], ["P", "r"]]
+++

Three circles are held: one of radius 10 about $A = (0, 0)$, one of radius 15 about $B = (60, 0)$ and one of radius 12 about
$C = (20, 50)$. Each lies outside the others.

A circle of center $P$ and radius $r$ touches all three. It is not said whether it touches any of them from outside, or goes round it.
How many such circles are there?

This is Apollonius' problem. A solver finds one, the nearest to where it starts. A designer choosing among them needs them
all, and needs to know that there are no more.
