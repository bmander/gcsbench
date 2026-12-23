+++
title = "A chain of twenty links, hung from two hooks"
task = "solve"
tags = ["least", "equilibrium", "center of mass", "distance"]
size = 170
exact = "the links' slopes go up by equal steps, here a quarter, from -2 to 2.75"
tex = "\\tan\\theta_k = \\tfrac{k - 8}{4},\\quad k = 0, \\ldots, 19"
holds = [
  "P0 = [0, 0]",
  "P20 = far",
  "dist(P{i}, P{i+1}) = 10",
  "y(P{j+2} - P{j+1})*x(P{j+1} - P{j})/10 - y(P{j+1} - P{j})*x(P{j+2} - P{j+1})/10 = x(P{j+2} - P{j+1})*x(P{j+1} - P{j})*(y(P2 - P1)/x(P2 - P1) - y(P1 - P0)/x(P1 - P0))/10",
]

[repeat]
i = 20
j = 19
m = 19

[let]
far = [131.08120705430736, 27.820816629939536]

[start]
P0 = [0, 0]
"P{m+1}" = ["x(far)*{m+1}/20", "y(far)*{m+1}/20 - 40*sin(pi*{m+1}/20)"]
P20 = "far"

[answer]
P0 = [0, 0]
"P{i+1}" = "P{i} + [1, ({i} - 8)/4]*10/sqrt(1 + (({i} - 8)/4)**2)"

[draw]
lines = [["P{i}", "P{i+1}"]]
+++

A chain is twenty straight links, each 10 long, joined end to end by loose pins at $P_0, P_1, \ldots, P_{20}$. Its ends are held by two hooks:
$P_0$ at $(0, 0)$ and $P_{20}$ at $(131.08120705430736, 27.820816629939536)$.

It hangs at rest, y up. Every link weighs the same, and its weight is spread evenly along it. So the chain takes the
shape in which its center of mass is as low as the links and the hooks let it be. Find where the pins are.

The lengths alone leave the chain eighteen ways to move. It is the weight that settles which shape it takes, and there is one lowest.
