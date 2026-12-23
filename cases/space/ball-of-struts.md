+++
title = "A ball of a hundred and twenty struts"
task = "solve"
tags = ["distance", "large", "rough start", "dome"]
size = 100
exact = "an icosahedron with the middles of its edges pushed out to the sphere through its corners"
tex = "50\\sqrt{2 - \\sqrt{2 + 2/\\sqrt5}\\,}\\ \\text{and}\\ \\tfrac{100}{1 + \\sqrt5}"
holds = [
  "P12 = 50*unit([0, 1, g] + [0, -1, g])",
  "P15 = 50*unit([0, 1, g] + [g, 0, 1])",
  "P24 = 50*unit([0, -1, g] + [g, 0, 1])",
  "dist(P0, P12) = shorter",
  "dist(P2, P12) = shorter",
  "dist(P0, P13) = shorter",
  "dist(P4, P13) = shorter",
  "dist(P0, P14) = shorter",
  "dist(P6, P14) = shorter",
  "dist(P0, P15) = shorter",
  "dist(P8, P15) = shorter",
  "dist(P0, P16) = shorter",
  "dist(P9, P16) = shorter",
  "dist(P1, P17) = shorter",
  "dist(P3, P17) = shorter",
  "dist(P1, P18) = shorter",
  "dist(P4, P18) = shorter",
  "dist(P1, P19) = shorter",
  "dist(P6, P19) = shorter",
  "dist(P1, P20) = shorter",
  "dist(P10, P20) = shorter",
  "dist(P1, P21) = shorter",
  "dist(P11, P21) = shorter",
  "dist(P2, P22) = shorter",
  "dist(P5, P22) = shorter",
  "dist(P2, P23) = shorter",
  "dist(P7, P23) = shorter",
  "dist(P2, P24) = shorter",
  "dist(P8, P24) = shorter",
  "dist(P2, P25) = shorter",
  "dist(P9, P25) = shorter",
  "dist(P3, P26) = shorter",
  "dist(P5, P26) = shorter",
  "dist(P3, P27) = shorter",
  "dist(P7, P27) = shorter",
  "dist(P3, P28) = shorter",
  "dist(P10, P28) = shorter",
  "dist(P3, P29) = shorter",
  "dist(P11, P29) = shorter",
  "dist(P4, P30) = shorter",
  "dist(P6, P30) = shorter",
  "dist(P4, P31) = shorter",
  "dist(P8, P31) = shorter",
  "dist(P4, P32) = shorter",
  "dist(P10, P32) = shorter",
  "dist(P5, P33) = shorter",
  "dist(P7, P33) = shorter",
  "dist(P5, P34) = shorter",
  "dist(P8, P34) = shorter",
  "dist(P5, P35) = shorter",
  "dist(P10, P35) = shorter",
  "dist(P6, P36) = shorter",
  "dist(P9, P36) = shorter",
  "dist(P6, P37) = shorter",
  "dist(P11, P37) = shorter",
  "dist(P7, P38) = shorter",
  "dist(P9, P38) = shorter",
  "dist(P7, P39) = shorter",
  "dist(P11, P39) = shorter",
  "dist(P8, P40) = shorter",
  "dist(P10, P40) = shorter",
  "dist(P9, P41) = shorter",
  "dist(P11, P41) = shorter",
  "dist(P12, P16) = longer",
  "dist(P12, P25) = longer",
  "dist(P13, P14) = longer",
  "dist(P13, P15) = longer",
  "dist(P13, P30) = longer",
  "dist(P13, P31) = longer",
  "dist(P14, P16) = longer",
  "dist(P14, P30) = longer",
  "dist(P14, P36) = longer",
  "dist(P15, P31) = longer",
  "dist(P16, P25) = longer",
  "dist(P16, P36) = longer",
  "dist(P17, P20) = longer",
  "dist(P17, P21) = longer",
  "dist(P17, P28) = longer",
  "dist(P17, P29) = longer",
  "dist(P18, P19) = longer",
  "dist(P18, P20) = longer",
  "dist(P18, P30) = longer",
  "dist(P18, P32) = longer",
  "dist(P19, P21) = longer",
  "dist(P19, P30) = longer",
  "dist(P19, P37) = longer",
  "dist(P20, P28) = longer",
  "dist(P20, P32) = longer",
  "dist(P21, P29) = longer",
  "dist(P21, P37) = longer",
  "dist(P22, P23) = longer",
  "dist(P22, P24) = longer",
  "dist(P22, P33) = longer",
  "dist(P22, P34) = longer",
  "dist(P23, P25) = longer",
  "dist(P23, P33) = longer",
  "dist(P23, P38) = longer",
  "dist(P24, P34) = longer",
  "dist(P25, P38) = longer",
  "dist(P26, P27) = longer",
  "dist(P26, P28) = longer",
  "dist(P26, P33) = longer",
  "dist(P26, P35) = longer",
  "dist(P27, P29) = longer",
  "dist(P27, P33) = longer",
  "dist(P27, P39) = longer",
  "dist(P28, P35) = longer",
  "dist(P29, P39) = longer",
  "dist(P31, P32) = longer",
  "dist(P31, P40) = longer",
  "dist(P32, P40) = longer",
  "dist(P34, P35) = longer",
  "dist(P34, P40) = longer",
  "dist(P35, P40) = longer",
  "dist(P36, P37) = longer",
  "dist(P36, P41) = longer",
  "dist(P37, P41) = longer",
  "dist(P38, P39) = longer",
  "dist(P38, P41) = longer",
  "dist(P39, P41) = longer",
]

[let]
g = "(1 + sqrt(5))/2"
shorter = "50*sqrt(2 - sqrt(2 + 2/sqrt(5)))"
longer = "50/g"

[start]
P0 = "50*unit([0, 1, g]) + 5*[sin(0*12.9898), sin(0*78.233), sin(0*37.719)]"
P1 = "50*unit([0, 1, -g]) + 5*[sin(1*12.9898), sin(1*78.233), sin(1*37.719)]"
P2 = "50*unit([0, -1, g]) + 5*[sin(2*12.9898), sin(2*78.233), sin(2*37.719)]"
P3 = "50*unit([0, -1, -g]) + 5*[sin(3*12.9898), sin(3*78.233), sin(3*37.719)]"
P4 = "50*unit([1, g, 0]) + 5*[sin(4*12.9898), sin(4*78.233), sin(4*37.719)]"
P5 = "50*unit([1, -g, 0]) + 5*[sin(5*12.9898), sin(5*78.233), sin(5*37.719)]"
P6 = "50*unit([-1, g, 0]) + 5*[sin(6*12.9898), sin(6*78.233), sin(6*37.719)]"
P7 = "50*unit([-1, -g, 0]) + 5*[sin(7*12.9898), sin(7*78.233), sin(7*37.719)]"
P8 = "50*unit([g, 0, 1]) + 5*[sin(8*12.9898), sin(8*78.233), sin(8*37.719)]"
P9 = "50*unit([-g, 0, 1]) + 5*[sin(9*12.9898), sin(9*78.233), sin(9*37.719)]"
P10 = "50*unit([g, 0, -1]) + 5*[sin(10*12.9898), sin(10*78.233), sin(10*37.719)]"
P11 = "50*unit([-g, 0, -1]) + 5*[sin(11*12.9898), sin(11*78.233), sin(11*37.719)]"
P12 = "50*unit([0, 1, g] + [0, -1, g])"
P13 = "50*unit([0, 1, g] + [1, g, 0]) + 5*[sin(13*12.9898), sin(13*78.233), sin(13*37.719)]"
P14 = "50*unit([0, 1, g] + [-1, g, 0]) + 5*[sin(14*12.9898), sin(14*78.233), sin(14*37.719)]"
P15 = "50*unit([0, 1, g] + [g, 0, 1])"
P16 = "50*unit([0, 1, g] + [-g, 0, 1]) + 5*[sin(16*12.9898), sin(16*78.233), sin(16*37.719)]"
P17 = "50*unit([0, 1, -g] + [0, -1, -g]) + 5*[sin(17*12.9898), sin(17*78.233), sin(17*37.719)]"
P18 = "50*unit([0, 1, -g] + [1, g, 0]) + 5*[sin(18*12.9898), sin(18*78.233), sin(18*37.719)]"
P19 = "50*unit([0, 1, -g] + [-1, g, 0]) + 5*[sin(19*12.9898), sin(19*78.233), sin(19*37.719)]"
P20 = "50*unit([0, 1, -g] + [g, 0, -1]) + 5*[sin(20*12.9898), sin(20*78.233), sin(20*37.719)]"
P21 = "50*unit([0, 1, -g] + [-g, 0, -1]) + 5*[sin(21*12.9898), sin(21*78.233), sin(21*37.719)]"
P22 = "50*unit([0, -1, g] + [1, -g, 0]) + 5*[sin(22*12.9898), sin(22*78.233), sin(22*37.719)]"
P23 = "50*unit([0, -1, g] + [-1, -g, 0]) + 5*[sin(23*12.9898), sin(23*78.233), sin(23*37.719)]"
P24 = "50*unit([0, -1, g] + [g, 0, 1])"
P25 = "50*unit([0, -1, g] + [-g, 0, 1]) + 5*[sin(25*12.9898), sin(25*78.233), sin(25*37.719)]"
P26 = "50*unit([0, -1, -g] + [1, -g, 0]) + 5*[sin(26*12.9898), sin(26*78.233), sin(26*37.719)]"
P27 = "50*unit([0, -1, -g] + [-1, -g, 0]) + 5*[sin(27*12.9898), sin(27*78.233), sin(27*37.719)]"
P28 = "50*unit([0, -1, -g] + [g, 0, -1]) + 5*[sin(28*12.9898), sin(28*78.233), sin(28*37.719)]"
P29 = "50*unit([0, -1, -g] + [-g, 0, -1]) + 5*[sin(29*12.9898), sin(29*78.233), sin(29*37.719)]"
P30 = "50*unit([1, g, 0] + [-1, g, 0]) + 5*[sin(30*12.9898), sin(30*78.233), sin(30*37.719)]"
P31 = "50*unit([1, g, 0] + [g, 0, 1]) + 5*[sin(31*12.9898), sin(31*78.233), sin(31*37.719)]"
P32 = "50*unit([1, g, 0] + [g, 0, -1]) + 5*[sin(32*12.9898), sin(32*78.233), sin(32*37.719)]"
P33 = "50*unit([1, -g, 0] + [-1, -g, 0]) + 5*[sin(33*12.9898), sin(33*78.233), sin(33*37.719)]"
P34 = "50*unit([1, -g, 0] + [g, 0, 1]) + 5*[sin(34*12.9898), sin(34*78.233), sin(34*37.719)]"
P35 = "50*unit([1, -g, 0] + [g, 0, -1]) + 5*[sin(35*12.9898), sin(35*78.233), sin(35*37.719)]"
P36 = "50*unit([-1, g, 0] + [-g, 0, 1]) + 5*[sin(36*12.9898), sin(36*78.233), sin(36*37.719)]"
P37 = "50*unit([-1, g, 0] + [-g, 0, -1]) + 5*[sin(37*12.9898), sin(37*78.233), sin(37*37.719)]"
P38 = "50*unit([-1, -g, 0] + [-g, 0, 1]) + 5*[sin(38*12.9898), sin(38*78.233), sin(38*37.719)]"
P39 = "50*unit([-1, -g, 0] + [-g, 0, -1]) + 5*[sin(39*12.9898), sin(39*78.233), sin(39*37.719)]"
P40 = "50*unit([g, 0, 1] + [g, 0, -1]) + 5*[sin(40*12.9898), sin(40*78.233), sin(40*37.719)]"
P41 = "50*unit([-g, 0, 1] + [-g, 0, -1]) + 5*[sin(41*12.9898), sin(41*78.233), sin(41*37.719)]"

[answer]
P0 = "50*unit([0, 1, g])"
P1 = "50*unit([0, 1, -g])"
P2 = "50*unit([0, -1, g])"
P3 = "50*unit([0, -1, -g])"
P4 = "50*unit([1, g, 0])"
P5 = "50*unit([1, -g, 0])"
P6 = "50*unit([-1, g, 0])"
P7 = "50*unit([-1, -g, 0])"
P8 = "50*unit([g, 0, 1])"
P9 = "50*unit([-g, 0, 1])"
P10 = "50*unit([g, 0, -1])"
P11 = "50*unit([-g, 0, -1])"
P12 = "50*unit(P0 + P2)"
P13 = "50*unit(P0 + P4)"
P14 = "50*unit(P0 + P6)"
P15 = "50*unit(P0 + P8)"
P16 = "50*unit(P0 + P9)"
P17 = "50*unit(P1 + P3)"
P18 = "50*unit(P1 + P4)"
P19 = "50*unit(P1 + P6)"
P20 = "50*unit(P1 + P10)"
P21 = "50*unit(P1 + P11)"
P22 = "50*unit(P2 + P5)"
P23 = "50*unit(P2 + P7)"
P24 = "50*unit(P2 + P8)"
P25 = "50*unit(P2 + P9)"
P26 = "50*unit(P3 + P5)"
P27 = "50*unit(P3 + P7)"
P28 = "50*unit(P3 + P10)"
P29 = "50*unit(P3 + P11)"
P30 = "50*unit(P4 + P6)"
P31 = "50*unit(P4 + P8)"
P32 = "50*unit(P4 + P10)"
P33 = "50*unit(P5 + P7)"
P34 = "50*unit(P5 + P8)"
P35 = "50*unit(P5 + P10)"
P36 = "50*unit(P6 + P9)"
P37 = "50*unit(P6 + P11)"
P38 = "50*unit(P7 + P9)"
P39 = "50*unit(P7 + P11)"
P40 = "50*unit(P8 + P10)"
P41 = "50*unit(P9 + P11)"

[draw]
lines = [["P0", "P12"], ["P2", "P12"], ["P0", "P13"], ["P4", "P13"], ["P0", "P14"], ["P6", "P14"], ["P0", "P15"], ["P8", "P15"], ["P0", "P16"], ["P9", "P16"], ["P1", "P17"], ["P3", "P17"], ["P1", "P18"], ["P4", "P18"], ["P1", "P19"], ["P6", "P19"], ["P1", "P20"], ["P10", "P20"], ["P1", "P21"], ["P11", "P21"], ["P2", "P22"], ["P5", "P22"], ["P2", "P23"], ["P7", "P23"], ["P2", "P24"], ["P8", "P24"], ["P2", "P25"], ["P9", "P25"], ["P3", "P26"], ["P5", "P26"], ["P3", "P27"], ["P7", "P27"], ["P3", "P28"], ["P10", "P28"], ["P3", "P29"], ["P11", "P29"], ["P4", "P30"], ["P6", "P30"], ["P4", "P31"], ["P8", "P31"], ["P4", "P32"], ["P10", "P32"], ["P5", "P33"], ["P7", "P33"], ["P5", "P34"], ["P8", "P34"], ["P5", "P35"], ["P10", "P35"], ["P6", "P36"], ["P9", "P36"], ["P6", "P37"], ["P11", "P37"], ["P7", "P38"], ["P9", "P38"], ["P7", "P39"], ["P11", "P39"], ["P8", "P40"], ["P10", "P40"], ["P9", "P41"], ["P11", "P41"], ["P12", "P15"], ["P12", "P16"], ["P12", "P24"], ["P12", "P25"], ["P13", "P14"], ["P13", "P15"], ["P13", "P30"], ["P13", "P31"], ["P14", "P16"], ["P14", "P30"], ["P14", "P36"], ["P15", "P24"], ["P15", "P31"], ["P16", "P25"], ["P16", "P36"], ["P17", "P20"], ["P17", "P21"], ["P17", "P28"], ["P17", "P29"], ["P18", "P19"], ["P18", "P20"], ["P18", "P30"], ["P18", "P32"], ["P19", "P21"], ["P19", "P30"], ["P19", "P37"], ["P20", "P28"], ["P20", "P32"], ["P21", "P29"], ["P21", "P37"], ["P22", "P23"], ["P22", "P24"], ["P22", "P33"], ["P22", "P34"], ["P23", "P25"], ["P23", "P33"], ["P23", "P38"], ["P24", "P34"], ["P25", "P38"], ["P26", "P27"], ["P26", "P28"], ["P26", "P33"], ["P26", "P35"], ["P27", "P29"], ["P27", "P33"], ["P27", "P39"], ["P28", "P35"], ["P29", "P39"], ["P31", "P32"], ["P31", "P40"], ["P32", "P40"], ["P34", "P35"], ["P34", "P40"], ["P35", "P40"], ["P36", "P37"], ["P36", "P41"], ["P37", "P41"], ["P38", "P39"], ["P38", "P41"], ["P39", "P41"]]
+++

A round frame of forty-two joints and a hundred and twenty straight struts, as a geodesic dome is built, but all the way round. Each joint is on a sphere of radius 50 about
the origin when the frame is as it should be.

It is an icosahedron whose edges have been broken in the middle. Joints $P_0$ to $P_{11}$ are the corners of the icosahedron, in the directions below, where $g = (1 + \sqrt5)/2$:

| corner | direction | corner | direction | corner | direction |
|---|---|---|---|---|---|
| $P_{0}$ | $(0, 1, g)$ | $P_{4}$ | $(1, g, 0)$ | $P_{8}$ | $(g, 0, 1)$ |
| $P_{1}$ | $(0, 1, -g)$ | $P_{5}$ | $(1, -g, 0)$ | $P_{9}$ | $(-g, 0, 1)$ |
| $P_{2}$ | $(0, -1, g)$ | $P_{6}$ | $(-1, g, 0)$ | $P_{10}$ | $(g, 0, -1)$ |
| $P_{3}$ | $(0, -1, -g)$ | $P_{7}$ | $(-1, -g, 0)$ | $P_{11}$ | $(-g, 0, -1)$ |

Joints $P_{12}$ to $P_{41}$ stand over the middles of its thirty edges, each pushed out to the sphere. The corners an edge runs between are in parentheses: $P_{12}$ (0, 2), $P_{13}$ (0, 4), $P_{14}$ (0, 6), $P_{15}$ (0, 8), $P_{16}$ (0, 9), $P_{17}$ (1, 3), $P_{18}$ (1, 4), $P_{19}$ (1, 6), $P_{20}$ (1, 10), $P_{21}$ (1, 11), $P_{22}$ (2, 5), $P_{23}$ (2, 7), $P_{24}$ (2, 8), $P_{25}$ (2, 9), $P_{26}$ (3, 5), $P_{27}$ (3, 7), $P_{28}$ (3, 10), $P_{29}$ (3, 11), $P_{30}$ (4, 6), $P_{31}$ (4, 8), $P_{32}$ (4, 10), $P_{33}$ (5, 7), $P_{34}$ (5, 8), $P_{35}$ (5, 10), $P_{36}$ (6, 9), $P_{37}$ (6, 11), $P_{38}$ (7, 9), $P_{39}$ (7, 11), $P_{40}$ (8, 10), $P_{41}$ (9, 11).

There are two lengths of strut. From each corner to the middles of the five edges that meet there run sixty of length $50\sqrt{2 - \sqrt{2 + 2/\sqrt5}}$, about 27.33.
Between the middles of the three edges round each of the twenty faces run sixty more, of length $50/g$, about 30.90.

Three joints round one face are held where they belong: $P_{12}$, $P_{15}$ and $P_{24}$, over the middles of the edges 0–2, 0–8 and 2–8, each 50 from the origin. All the others start out of place, by up to 5 along each
axis. Find them all.

The frame bulges outward everywhere: no joint is dented in. The middles are nearly flat to their neighbors, and one that is pushed far enough snaps through and stays there, with every strut
still at its length. So the lengths have many solutions, and the one asked for is the one near the start.
