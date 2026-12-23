+++
title = "A sheet of thirty-six facets, folded by Miura's pattern"
task = "move"
tags = ["mechanism", "hinge", "over-constrained", "large", "origami"]
sends = ["w"]
size = 170
frames = 24
exact = "every facet tilted alike, each a mirror image of its neighbors"
tex = "w = \\frac{120\\sqrt3\\cos\\theta}{\\sqrt{1 + 3\\cos^2\\theta}}"
holds = [
  "at(f0, 0, 0, 0) = [0, 0, 0]",
  "at(f5, 20, 0, 0) = [w, 0, 0]",
  "z(at(f24, 0, 0, 0)) = 0",
  "at(f{h + (h-h%5)/5}, 20, 0, 0) = at(f{h + (h-h%5)/5 + 1}, 0, 0, 0)",
  "at(f{h + (h-h%5)/5}, 20 + 10*(-1)**{h%5}, 10*sqrt(3), 0) = at(f{h + (h-h%5)/5 + 1}, -10*(-1)**{h%5}, 10*sqrt(3), 0)",
  "at(f{v}, 10*(-1)**{v%6}, 10*sqrt(3), 0) = at(f{v+6}, 0, 0, 0)",
  "at(f{v}, 20 + 10*(-1)**{v%6}, 10*sqrt(3), 0) = at(f{v+6}, 20, 0, 0)",
]

[repeat]
k = 36
h = 30
v = 30

[let]
tilt = "rad(25 + 50*s)"
root = "sqrt(1 + 3*cos(tilt)**2)"
sx = "20*sqrt(3)*cos(tilt)/root"
sy = "20/root"
ly = "20*sqrt(1 - 0.75*sin(tilt)**2)"
lz = "10*sqrt(3)*sin(tilt)"
w = "6*sx"

[answer]
"f{k}" = "frame([{k%6}*sx, {(k-k%6)/6}*ly + {k%2}*sy, {((k-k%6)/6)%2}*lz], [sx, (-1)**{k%6}*sy, 0]/20, ([0, ly, (-1)**{(k-k%6)/6}*lz]/20 - 0.5*(-1)**{k%6}*[sx, (-1)**{k%6}*sy, 0]/20)*2/sqrt(3))"

[parts]
"f{k}" = [{ sheet = [0, 0, 20, 0, "20 + 10*(-1)**{k%6}", "10*sqrt(3)", "10*(-1)**{k%6}", "10*sqrt(3)"] }]
+++

A sheet is creased into thirty-six flat, rigid facets, six columns of six. Every facet is a parallelogram with sides of 20 and
angles of 60 and 120 degrees. In the even columns, the first among them, a facet leans to the right and in the odd ones to the left, so
that the creases across the sheet zigzag. The facets are the parts $f_0$ to $f_{35}$, counted along each row from the left, and the rows from the front.

Each facet's own frame has its origin at the facet's front left corner, its x axis along the front edge and its y axis in
the facet, so that its corners in turn are $(0, 0)$, $(20, 0)$, $(20 \pm 10, 10\sqrt3)$ and $(\pm 10, 10\sqrt3)$, with $+$ in an even column and $-$ in an odd one.

Every facet is hinged to its neighbors along the whole edge they share: thirty hinges between columns and thirty between rows.

The front left corner of $f_0$ is held at the origin. The front right corner of $f_5$ is on the x axis, a distance $w$ to the right. The front left corner of $f_{24}$ stays in the plane
$z = 0$. At the start the sheet is a little folded: the first row slopes up from the front to the back, the second down, and so on by turns. Each
frame gives $w$, and the sheet is folded until its facets are steep. Find where they all stand.

Sixty hinges among thirty-six parts take away 300 freedoms where there are 216 to take, and the sheet still folds, all of it at once and
in one way only: Koryo Miura packed solar panels with it. Nearly every hinge repeats something the others say, and at every
pose. When the sheet is flat it could begin to fold in very many ways, and the start is not far from there.
