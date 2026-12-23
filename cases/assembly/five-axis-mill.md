+++
title = "A five-axis table that holds a freeform part square to the tool"
task = "move"
tags = ["NURBS surface", "normal", "revolute", "machine"]
sends = ["px", "py"]
size = 100
frames = 48
exact = "the table turns the part's normal at (px, py) upright: A by the slope, C by the way it leans"
holds = [
  "at(cradle, 0, 0, 0) = [0, 0, 0]",
  "along(cradle, 1, 0, 0) = [1, 0, 0]",
  "at(table, 0, 0, 0) = at(cradle, 0, 0, -20)",
  "along(table, 0, 0, 1) = along(cradle, 0, 0, 1)",
  "along(tool, 1, 0, 0) = [1, 0, 0]",
  "along(tool, 0, 0, 1) = [0, 0, 1]",
  "x(into(table, T)) = px",
  "y(into(table, T)) = py",
  "nearest(work, into(table, T)) = into(table, T)",
  "at(tool, 0, 0, 0) = T",
  "along(table, normal(work, into(table, T))) = [0, 0, 1]",
]

[shapes.work]
degrees = [2, 2]
poles = [
  [[-40, -40, 4], [-40, 0, 12], [-40, 40, 8]],
  [[0, -40, 16], [0, 0, 50], [0, 40, 12]],
  [[40, -40, 6], [40, 0, 14], [40, 40, 2]],
]
weights = [[1, 1, 1], [1, 2, 1], [1, 1, 1]]
on = "table"

[let]
contact = "patch(work, 0.5 + 0.3*cos(2*pi*s), 0.5 + 0.3*sin(2*pi*s))"
n = "normal(work, contact)"
px = "x(contact)"
py = "y(contact)"
c = "pi/2 - atan2(y(n), x(n))"
a = "acos(z(n))"

[answer]
cradle = "frame([0, 0, 0], [1, 0, 0], [0, cos(a), sin(a)])"
table = "frame(at(cradle, 0, 0, -20), along(cradle, cos(c), sin(c), 0), along(cradle, -sin(c), cos(c), 0))"
T = "at(table, contact)"
tool = "frame(T, [1, 0, 0], [0, 1, 0])"

[parts]
cradle = [{ box = [-62, -16, -28, 62, 16, -24] }, { box = [-62, -16, -28, -58, 16, 8] }, { box = [58, -16, -28, 62, 16, 8] }, { cylinder = [-72, 0, 0, -62, 0, 0, 5] }, { cylinder = [62, 0, 0, 72, 0, 0, 5] }]
table = [{ cylinder = [0, 0, -4, 0, 0, 0, 56] }]
tool = [{ cylinder = [0, 0, 0, 0, 0, 30, 2] }, { cylinder = [0, 0, 30, 0, 0, 50, 8] }]

[draw]
trace = [["tool", 0, 0, 0]]
+++

The table and the tool of a five-axis milling machine, in three rigid parts.

- The **cradle** tilts about the x axis: its own origin is at the world's, and its own x axis along the world's.
- The **table** turns on the cradle: its own origin is at the cradle's $(0, 0, -20)$, and its own z axis along the
  cradle's.
- The **tool** moves three ways and never turns: its own axes stay parallel to the world's. Its tip is its own origin.

A workpiece is fixed to the table. Its top is one patch of a NURBS surface, quadratic both ways, whose poles stand
in the table's own frame at the heights

| | y = -40 | y = 0 | y = 40 |
|---|---|---|---|
| x = -40 | 4 | 12 | 8 |
| x = 0 | 16 | 50 | 12 |
| x = 40 | 6 | 14 | 2 |

The middle pole has the weight 2 and the others 1.

The tip of the tool touches the workpiece at the point $T$, which goes once round the hump: its first two coordinates in the
table's own frame, $(p_x, p_y)$, are given each frame. The machine tilts and turns the workpiece so that its
surface at $T$ is level, facing up, square to the tool. Find where the three parts stand, and $T$ in space.

The cradle leans only one way: its own z axis tips toward negative y. Tilted the other way, with the table turned half round, the machine
could cut the same point; it is not asked to do that.
