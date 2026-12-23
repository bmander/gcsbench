+++
title = "The ellipse that touches five lines"
task = "solve"
tags = ["ellipse", "tangent"]
size = 120
exact = "the lines are the tangents of an ellipse whose axes are 60 and 30, turned by atan(3/4)"
holds = [
  "dot(A - C, B - C)/120 = 0",
  "off(C, [4, -37], [52, -1]) = sqrt(dot([-0.6, 0.8], A - C)**2 + dot([-0.6, 0.8], B - C)**2)",
  "off(C, [52, -1], [70, 50]) = sqrt(dot([-51, 18], A - C)**2 + dot([-51, 18], B - C)**2)/sqrt(2925)",
  "off(C, [70, 50], [-20, 45]) = sqrt(dot([5, -90], A - C)**2 + dot([5, -90], B - C)**2)/sqrt(8125)",
  "off(C, [-20, 45], [-50, -40]) = sqrt(dot([85, -30], A - C)**2 + dot([85, -30], B - C)**2)/sqrt(8125)",
  "off(C, [-50, -40], [4, -37]) = sqrt(dot([-3, 54], A - C)**2 + dot([-3, 54], B - C)**2)/sqrt(2925)",
]

[start]
C = [5, 0]
A = [50, 10]
B = [0, 25]

[answer]
C = [10, 5]
A = [58, 41]
B = [-8, 29]

[shapes.rim]
degree = 2
poles = ["A", "A + B - C", "B", "2*C - A + B - C", "2*C - A", "C - (A - C) - (B - C)", "2*C - B", "A - (B - C)", "A"]
weights = [1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1, 0.7071067811865476, 1]
knots = [0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 4]

[draw]
lines = [[[4, -37], [52, -1]], [[52, -1], [70, 50]], [[70, 50], [-20, 45]], [[-20, 45], [-50, -40]], [[-50, -40], [4, -37]], ["C", "A"], ["C", "B"]]
+++

A pentagon has its corners held at $(4, -37)$, $(52, -1)$, $(70, 50)$, $(-20, 45)$ and $(-50, -40)$, in that order round it.

An ellipse inside it touches all five of its sides. Nothing else is said of it: neither where its center is, nor how
long or wide it is, nor which way it lies. Five lines are just enough, and there is one such ellipse.

Find its center $C$, the end $A$ of its long axis on the right, and the end $B$ of its short axis on the left, a quarter turn anticlockwise from
$A$. The start is an ellipse of about the right size, nearly level.

It takes five numbers to say where an ellipse is, and every one of the five tangencies has all of them in it.
