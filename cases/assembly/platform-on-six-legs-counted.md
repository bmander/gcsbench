+++
title = "Every way a platform can stand on six legs"
task = "diagnose"
tags = ["rigid", "distance", "every solution", "robot"]
size = 120
exact = "forty ways in all, of which sixteen are real"

[diagnosis]
solutions = 16

[start]
platform = "frame([-15, -35, 30], turn([1, 0, 0], [0, 0, 1], 0.5), turn([0, 1, 0], [0, 0, 1], 0.5))"

[parts]
platform = [{ sheet = [23, 19, -23, 11, -11, -35, 29, -12] }]

[draw]
lines = [[[50, 1, -2], ["platform", 18, 13, -5]], [[47, 16, -1], ["platform", 23, 19, -5]], [[-41, 26, -2], ["platform", 23, 19, 0]], [[-50, -1, -3], ["platform", -23, 11, 6]], [[11, -53, 2], ["platform", -11, -35, 5]], [[52, -4, -1], ["platform", 29, -12, -8]]]
+++

A rigid **platform** stands on six straight legs, as in a flight simulator. Each leg runs from a foot, which is held, to a joint on the platform, and is free to
swing at both ends. The legs' lengths are known:

| leg | foot | joint, in the platform's own frame | length |
|---|---|---|---|
| 1 | $(50, 1, -2)$ | $(18, 13, -5)$ | 68 |
| 2 | $(47, 16, -1)$ | $(23, 19, -5)$ | 67 |
| 3 | $(-41, 26, -2)$ | $(23, 19, 0)$ | 58 |
| 4 | $(-50, -1, -3)$ | $(-23, 11, 6)$ | 54 |
| 5 | $(11, -53, 2)$ | $(-11, -35, 5)$ | 54 |
| 6 | $(52, -4, -1)$ | $(29, -12, -8)$ | 61 |

How many ways are there for the platform to stand? The legs may pass through one another and through the platform, and it may stand below its feet as well as above
them. It is one rigid part, and is never a mirror image of itself.

A platform on six legs can stand in at most forty ways, counting those with complex coordinates. For these lengths sixteen of the forty are real, and no two of
those are near each other. This is what such a robot must sort out when it is switched on and knows only how long its legs are.
