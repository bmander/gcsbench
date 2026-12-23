+++
title = "Three sides that make no triangle"
task = "diagnose"
tags = ["distance", "no solution"]
size = 100
exact = "40 + 59 < 100"

[diagnosis]
conflict = true

[start]
A = [0, 0]
B = [100, 0]
C = [41, 6]

[draw]
lines = [["A", "B"], ["B", "C"], ["C", "A"]]
+++

A triangle $ABC$ has $A$ held at $(0, 0)$, $B$ on the x axis, and sides $AB = 100$, $BC = 59$ and $CA = 40$.

There is no such triangle: the two short sides fall 1 short of meeting. No constraint says anything twice, and there are as many as
there are numbers to find, so counting finds nothing wrong. The three lengths conflict all the same.

A solver that only says its iterations did not settle has not answered: that is what it says too where there is a solution and it missed
it.
