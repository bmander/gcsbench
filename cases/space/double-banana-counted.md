+++
title = "The double banana"
task = "diagnose"
tags = ["distance", "over-constrained", "theorem"]
size = 25
exact = "18 distances of rank 17 between 8 points"

[diagnosis]
freedoms = 7
redundant = true
conflict = false

[start]
H = [0, 0, 12]
K = [0, 0, -12]
A = [3, 4, 0]
B = [3, -4, 0]
C = [9, 0, 0]
D = [-4, 3, 0]
E = [-4, -3, 0]
F = [-9, 0, 0]

[draw]
lines = [["A", "B"], ["B", "C"], ["C", "A"], ["H", "A"], ["H", "B"], ["H", "C"], ["K", "A"], ["K", "B"], ["K", "C"], ["D", "E"], ["E", "F"], ["F", "D"], ["H", "D"], ["H", "E"], ["H", "F"], ["K", "D"], ["K", "E"], ["K", "F"]]
+++

Eight points in space and eighteen distances between them, with nothing held in place.

The points $A$, $B$ and $C$ are a triangle, with $AB = 8$ and $BC = CA = 2\sqrt{13}$. Each is tied to both $H$ and $K$:
$HA = HB = KA = KB = 13$ and $HC = KC = 15$. The points $D$, $E$ and $F$ are another, with $DE = 6$ and
$EF = FD = \sqrt{34}$, and are tied to the same two: $HD = HE = KD = KE = 13$ and $HF = KF = 15$. The start is a
true position.

Counted, $3 \cdot 8 - 18 = 6$: the figure should be rigid, and free only to move as a whole. It is not. Each
half is rigid by itself and fixes the distance $HK$, so that is said twice, and the halves swing about the
line $HK$ like two bananas held by their ends. Counting the six motions of the whole, there are
seven freedoms, one distance too many, and no conflict.
