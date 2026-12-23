+++
title = "A dodecahedron, folded up from its net"
task = "solve"
tags = ["hinge", "rigid", "origami", "closed"]
size = 60
exact = "every hinge folds by atan(2), so that the faces meet at 116.565°"
tex = "\\varphi = \\arctan 2"
holds = [
  "at(f0, 0, 0, 0) = [0, 0, 0]",
  "along(f0, 1, 0, 0) = [1, 0, 0]",
  "along(f0, 0, 0, 1) = [0, 0, 1]",
  "at(f0, r*cos(rad(-36)), r*sin(rad(-36)), 0) = at(f1, r*cos(rad(36)), r*sin(rad(36)), 0)",
  "at(f0, r*cos(rad(36)), r*sin(rad(36)), 0) = at(f1, r*cos(rad(-36)), r*sin(rad(-36)), 0)",
  "at(f0, r*cos(rad(36)), r*sin(rad(36)), 0) = at(f2, r*cos(rad(36)), r*sin(rad(36)), 0)",
  "at(f0, r*cos(rad(108)), r*sin(rad(108)), 0) = at(f2, r*cos(rad(-36)), r*sin(rad(-36)), 0)",
  "at(f0, r*cos(rad(108)), r*sin(rad(108)), 0) = at(f3, r*cos(rad(36)), r*sin(rad(36)), 0)",
  "at(f0, r*cos(rad(180)), r*sin(rad(180)), 0) = at(f3, r*cos(rad(-36)), r*sin(rad(-36)), 0)",
  "at(f0, r*cos(rad(180)), r*sin(rad(180)), 0) = at(f4, r*cos(rad(36)), r*sin(rad(36)), 0)",
  "at(f0, r*cos(rad(252)), r*sin(rad(252)), 0) = at(f4, r*cos(rad(-36)), r*sin(rad(-36)), 0)",
  "at(f0, r*cos(rad(252)), r*sin(rad(252)), 0) = at(f5, r*cos(rad(36)), r*sin(rad(36)), 0)",
  "at(f0, r*cos(rad(-36)), r*sin(rad(-36)), 0) = at(f5, r*cos(rad(-36)), r*sin(rad(-36)), 0)",
  "at(f1, r*cos(rad(108)), r*sin(rad(108)), 0) = at(f6, r*cos(rad(36)), r*sin(rad(36)), 0)",
  "at(f1, r*cos(rad(180)), r*sin(rad(180)), 0) = at(f6, r*cos(rad(-36)), r*sin(rad(-36)), 0)",
  "at(f6, r*cos(rad(180)), r*sin(rad(180)), 0) = at(f7, r*cos(rad(36)), r*sin(rad(36)), 0)",
  "at(f6, r*cos(rad(252)), r*sin(rad(252)), 0) = at(f7, r*cos(rad(-36)), r*sin(rad(-36)), 0)",
  "at(f7, r*cos(rad(36)), r*sin(rad(36)), 0) = at(f8, r*cos(rad(36)), r*sin(rad(36)), 0)",
  "at(f7, r*cos(rad(108)), r*sin(rad(108)), 0) = at(f8, r*cos(rad(-36)), r*sin(rad(-36)), 0)",
  "at(f7, r*cos(rad(108)), r*sin(rad(108)), 0) = at(f9, r*cos(rad(36)), r*sin(rad(36)), 0)",
  "at(f7, r*cos(rad(180)), r*sin(rad(180)), 0) = at(f9, r*cos(rad(-36)), r*sin(rad(-36)), 0)",
  "at(f7, r*cos(rad(180)), r*sin(rad(180)), 0) = at(f10, r*cos(rad(36)), r*sin(rad(36)), 0)",
  "at(f7, r*cos(rad(252)), r*sin(rad(252)), 0) = at(f10, r*cos(rad(-36)), r*sin(rad(-36)), 0)",
  "at(f7, r*cos(rad(252)), r*sin(rad(252)), 0) = at(f11, r*cos(rad(36)), r*sin(rad(36)), 0)",
  "at(f7, r*cos(rad(-36)), r*sin(rad(-36)), 0) = at(f11, r*cos(rad(-36)), r*sin(rad(-36)), 0)",
  "at(f1, r*cos(rad(252)), r*sin(rad(252)), 0) = at(f2, r*cos(rad(108)), r*sin(rad(108)), 0)",
  "at(f1, r*cos(rad(-36)), r*sin(rad(-36)), 0) = at(f2, r*cos(rad(36)), r*sin(rad(36)), 0)",
  "at(f1, r*cos(rad(36)), r*sin(rad(36)), 0) = at(f5, r*cos(rad(-36)), r*sin(rad(-36)), 0)",
  "at(f1, r*cos(rad(108)), r*sin(rad(108)), 0) = at(f5, r*cos(rad(252)), r*sin(rad(252)), 0)",
  "at(f1, r*cos(rad(180)), r*sin(rad(180)), 0) = at(f11, r*cos(rad(252)), r*sin(rad(252)), 0)",
  "at(f1, r*cos(rad(252)), r*sin(rad(252)), 0) = at(f11, r*cos(rad(180)), r*sin(rad(180)), 0)",
  "at(f2, r*cos(rad(252)), r*sin(rad(252)), 0) = at(f3, r*cos(rad(108)), r*sin(rad(108)), 0)",
  "at(f2, r*cos(rad(-36)), r*sin(rad(-36)), 0) = at(f3, r*cos(rad(36)), r*sin(rad(36)), 0)",
  "at(f2, r*cos(rad(180)), r*sin(rad(180)), 0) = at(f10, r*cos(rad(252)), r*sin(rad(252)), 0)",
  "at(f2, r*cos(rad(252)), r*sin(rad(252)), 0) = at(f10, r*cos(rad(180)), r*sin(rad(180)), 0)",
  "at(f2, r*cos(rad(108)), r*sin(rad(108)), 0) = at(f11, r*cos(rad(180)), r*sin(rad(180)), 0)",
  "at(f2, r*cos(rad(180)), r*sin(rad(180)), 0) = at(f11, r*cos(rad(108)), r*sin(rad(108)), 0)",
  "at(f3, r*cos(rad(252)), r*sin(rad(252)), 0) = at(f4, r*cos(rad(108)), r*sin(rad(108)), 0)",
  "at(f3, r*cos(rad(-36)), r*sin(rad(-36)), 0) = at(f4, r*cos(rad(36)), r*sin(rad(36)), 0)",
  "at(f3, r*cos(rad(180)), r*sin(rad(180)), 0) = at(f9, r*cos(rad(252)), r*sin(rad(252)), 0)",
  "at(f3, r*cos(rad(252)), r*sin(rad(252)), 0) = at(f9, r*cos(rad(180)), r*sin(rad(180)), 0)",
  "at(f3, r*cos(rad(108)), r*sin(rad(108)), 0) = at(f10, r*cos(rad(180)), r*sin(rad(180)), 0)",
  "at(f3, r*cos(rad(180)), r*sin(rad(180)), 0) = at(f10, r*cos(rad(108)), r*sin(rad(108)), 0)",
  "at(f4, r*cos(rad(252)), r*sin(rad(252)), 0) = at(f5, r*cos(rad(108)), r*sin(rad(108)), 0)",
  "at(f4, r*cos(rad(-36)), r*sin(rad(-36)), 0) = at(f5, r*cos(rad(36)), r*sin(rad(36)), 0)",
  "at(f4, r*cos(rad(180)), r*sin(rad(180)), 0) = at(f8, r*cos(rad(252)), r*sin(rad(252)), 0)",
  "at(f4, r*cos(rad(252)), r*sin(rad(252)), 0) = at(f8, r*cos(rad(180)), r*sin(rad(180)), 0)",
  "at(f4, r*cos(rad(108)), r*sin(rad(108)), 0) = at(f9, r*cos(rad(180)), r*sin(rad(180)), 0)",
  "at(f4, r*cos(rad(180)), r*sin(rad(180)), 0) = at(f9, r*cos(rad(108)), r*sin(rad(108)), 0)",
  "at(f5, r*cos(rad(180)), r*sin(rad(180)), 0) = at(f6, r*cos(rad(108)), r*sin(rad(108)), 0)",
  "at(f5, r*cos(rad(252)), r*sin(rad(252)), 0) = at(f6, r*cos(rad(36)), r*sin(rad(36)), 0)",
  "at(f5, r*cos(rad(108)), r*sin(rad(108)), 0) = at(f8, r*cos(rad(180)), r*sin(rad(180)), 0)",
  "at(f5, r*cos(rad(180)), r*sin(rad(180)), 0) = at(f8, r*cos(rad(108)), r*sin(rad(108)), 0)",
  "at(f6, r*cos(rad(108)), r*sin(rad(108)), 0) = at(f8, r*cos(rad(108)), r*sin(rad(108)), 0)",
  "at(f6, r*cos(rad(180)), r*sin(rad(180)), 0) = at(f8, r*cos(rad(36)), r*sin(rad(36)), 0)",
  "at(f6, r*cos(rad(252)), r*sin(rad(252)), 0) = at(f11, r*cos(rad(-36)), r*sin(rad(-36)), 0)",
  "at(f6, r*cos(rad(-36)), r*sin(rad(-36)), 0) = at(f11, r*cos(rad(252)), r*sin(rad(252)), 0)",
  "at(f8, r*cos(rad(252)), r*sin(rad(252)), 0) = at(f9, r*cos(rad(108)), r*sin(rad(108)), 0)",
  "at(f8, r*cos(rad(-36)), r*sin(rad(-36)), 0) = at(f9, r*cos(rad(36)), r*sin(rad(36)), 0)",
  "at(f9, r*cos(rad(252)), r*sin(rad(252)), 0) = at(f10, r*cos(rad(108)), r*sin(rad(108)), 0)",
  "at(f9, r*cos(rad(-36)), r*sin(rad(-36)), 0) = at(f10, r*cos(rad(36)), r*sin(rad(36)), 0)",
  "at(f10, r*cos(rad(252)), r*sin(rad(252)), 0) = at(f11, r*cos(rad(108)), r*sin(rad(108)), 0)",
  "at(f10, r*cos(rad(-36)), r*sin(rad(-36)), 0) = at(f11, r*cos(rad(36)), r*sin(rad(36)), 0)",
]

[let]
r = "10/sin(pi/5)"
h = "10/tan(pi/5)"
c = "1/sqrt(5)"
d = "2/sqrt(5)"

[start]
f0 = "frame([0, 0, 0], [1, 0, 0], [0, 1, 0])"
f1 = "frame(at(f0, h*cos(rad(0)), h*sin(rad(0)), 0) + h*(cos(rad(8))*along(f0, cos(rad(0)), sin(rad(0)), 0) + sin(rad(8))*along(f0, 0, 0, 1)), -1*(cos(rad(8))*along(f0, cos(rad(0)), sin(rad(0)), 0) + sin(rad(8))*along(f0, 0, 0, 1)), along(f0, sin(rad(0)), -cos(rad(0)), 0))"
f2 = "frame(at(f0, h*cos(rad(72)), h*sin(rad(72)), 0) + h*(cos(rad(8))*along(f0, cos(rad(72)), sin(rad(72)), 0) + sin(rad(8))*along(f0, 0, 0, 1)), -1*(cos(rad(8))*along(f0, cos(rad(72)), sin(rad(72)), 0) + sin(rad(8))*along(f0, 0, 0, 1)), along(f0, sin(rad(72)), -cos(rad(72)), 0))"
f3 = "frame(at(f0, h*cos(rad(144)), h*sin(rad(144)), 0) + h*(cos(rad(8))*along(f0, cos(rad(144)), sin(rad(144)), 0) + sin(rad(8))*along(f0, 0, 0, 1)), -1*(cos(rad(8))*along(f0, cos(rad(144)), sin(rad(144)), 0) + sin(rad(8))*along(f0, 0, 0, 1)), along(f0, sin(rad(144)), -cos(rad(144)), 0))"
f4 = "frame(at(f0, h*cos(rad(216)), h*sin(rad(216)), 0) + h*(cos(rad(8))*along(f0, cos(rad(216)), sin(rad(216)), 0) + sin(rad(8))*along(f0, 0, 0, 1)), -1*(cos(rad(8))*along(f0, cos(rad(216)), sin(rad(216)), 0) + sin(rad(8))*along(f0, 0, 0, 1)), along(f0, sin(rad(216)), -cos(rad(216)), 0))"
f5 = "frame(at(f0, h*cos(rad(288)), h*sin(rad(288)), 0) + h*(cos(rad(8))*along(f0, cos(rad(288)), sin(rad(288)), 0) + sin(rad(8))*along(f0, 0, 0, 1)), -1*(cos(rad(8))*along(f0, cos(rad(288)), sin(rad(288)), 0) + sin(rad(8))*along(f0, 0, 0, 1)), along(f0, sin(rad(288)), -cos(rad(288)), 0))"
f6 = "frame(at(f1, h*cos(rad(144)), h*sin(rad(144)), 0) + h*(cos(rad(8))*along(f1, cos(rad(144)), sin(rad(144)), 0) + sin(rad(8))*along(f1, 0, 0, 1)), -1*(cos(rad(8))*along(f1, cos(rad(144)), sin(rad(144)), 0) + sin(rad(8))*along(f1, 0, 0, 1)), along(f1, sin(rad(144)), -cos(rad(144)), 0))"
f7 = "frame(at(f6, h*cos(rad(216)), h*sin(rad(216)), 0) + h*(cos(rad(8))*along(f6, cos(rad(216)), sin(rad(216)), 0) + sin(rad(8))*along(f6, 0, 0, 1)), -1*(cos(rad(8))*along(f6, cos(rad(216)), sin(rad(216)), 0) + sin(rad(8))*along(f6, 0, 0, 1)), along(f6, sin(rad(216)), -cos(rad(216)), 0))"
f8 = "frame(at(f7, h*cos(rad(72)), h*sin(rad(72)), 0) + h*(cos(rad(8))*along(f7, cos(rad(72)), sin(rad(72)), 0) + sin(rad(8))*along(f7, 0, 0, 1)), -1*(cos(rad(8))*along(f7, cos(rad(72)), sin(rad(72)), 0) + sin(rad(8))*along(f7, 0, 0, 1)), along(f7, sin(rad(72)), -cos(rad(72)), 0))"
f9 = "frame(at(f7, h*cos(rad(144)), h*sin(rad(144)), 0) + h*(cos(rad(8))*along(f7, cos(rad(144)), sin(rad(144)), 0) + sin(rad(8))*along(f7, 0, 0, 1)), -1*(cos(rad(8))*along(f7, cos(rad(144)), sin(rad(144)), 0) + sin(rad(8))*along(f7, 0, 0, 1)), along(f7, sin(rad(144)), -cos(rad(144)), 0))"
f10 = "frame(at(f7, h*cos(rad(216)), h*sin(rad(216)), 0) + h*(cos(rad(8))*along(f7, cos(rad(216)), sin(rad(216)), 0) + sin(rad(8))*along(f7, 0, 0, 1)), -1*(cos(rad(8))*along(f7, cos(rad(216)), sin(rad(216)), 0) + sin(rad(8))*along(f7, 0, 0, 1)), along(f7, sin(rad(216)), -cos(rad(216)), 0))"
f11 = "frame(at(f7, h*cos(rad(288)), h*sin(rad(288)), 0) + h*(cos(rad(8))*along(f7, cos(rad(288)), sin(rad(288)), 0) + sin(rad(8))*along(f7, 0, 0, 1)), -1*(cos(rad(8))*along(f7, cos(rad(288)), sin(rad(288)), 0) + sin(rad(8))*along(f7, 0, 0, 1)), along(f7, sin(rad(288)), -cos(rad(288)), 0))"

[answer]
f0 = "frame([0, 0, 0], [1, 0, 0], [0, 1, 0])"
f1 = "frame(at(f0, h*cos(rad(0)), h*sin(rad(0)), 0) + h*(c*along(f0, cos(rad(0)), sin(rad(0)), 0) + d*along(f0, 0, 0, 1)), -1*(c*along(f0, cos(rad(0)), sin(rad(0)), 0) + d*along(f0, 0, 0, 1)), along(f0, sin(rad(0)), -cos(rad(0)), 0))"
f2 = "frame(at(f0, h*cos(rad(72)), h*sin(rad(72)), 0) + h*(c*along(f0, cos(rad(72)), sin(rad(72)), 0) + d*along(f0, 0, 0, 1)), -1*(c*along(f0, cos(rad(72)), sin(rad(72)), 0) + d*along(f0, 0, 0, 1)), along(f0, sin(rad(72)), -cos(rad(72)), 0))"
f3 = "frame(at(f0, h*cos(rad(144)), h*sin(rad(144)), 0) + h*(c*along(f0, cos(rad(144)), sin(rad(144)), 0) + d*along(f0, 0, 0, 1)), -1*(c*along(f0, cos(rad(144)), sin(rad(144)), 0) + d*along(f0, 0, 0, 1)), along(f0, sin(rad(144)), -cos(rad(144)), 0))"
f4 = "frame(at(f0, h*cos(rad(216)), h*sin(rad(216)), 0) + h*(c*along(f0, cos(rad(216)), sin(rad(216)), 0) + d*along(f0, 0, 0, 1)), -1*(c*along(f0, cos(rad(216)), sin(rad(216)), 0) + d*along(f0, 0, 0, 1)), along(f0, sin(rad(216)), -cos(rad(216)), 0))"
f5 = "frame(at(f0, h*cos(rad(288)), h*sin(rad(288)), 0) + h*(c*along(f0, cos(rad(288)), sin(rad(288)), 0) + d*along(f0, 0, 0, 1)), -1*(c*along(f0, cos(rad(288)), sin(rad(288)), 0) + d*along(f0, 0, 0, 1)), along(f0, sin(rad(288)), -cos(rad(288)), 0))"
f6 = "frame(at(f1, h*cos(rad(144)), h*sin(rad(144)), 0) + h*(c*along(f1, cos(rad(144)), sin(rad(144)), 0) + d*along(f1, 0, 0, 1)), -1*(c*along(f1, cos(rad(144)), sin(rad(144)), 0) + d*along(f1, 0, 0, 1)), along(f1, sin(rad(144)), -cos(rad(144)), 0))"
f7 = "frame(at(f6, h*cos(rad(216)), h*sin(rad(216)), 0) + h*(c*along(f6, cos(rad(216)), sin(rad(216)), 0) + d*along(f6, 0, 0, 1)), -1*(c*along(f6, cos(rad(216)), sin(rad(216)), 0) + d*along(f6, 0, 0, 1)), along(f6, sin(rad(216)), -cos(rad(216)), 0))"
f8 = "frame(at(f7, h*cos(rad(72)), h*sin(rad(72)), 0) + h*(c*along(f7, cos(rad(72)), sin(rad(72)), 0) + d*along(f7, 0, 0, 1)), -1*(c*along(f7, cos(rad(72)), sin(rad(72)), 0) + d*along(f7, 0, 0, 1)), along(f7, sin(rad(72)), -cos(rad(72)), 0))"
f9 = "frame(at(f7, h*cos(rad(144)), h*sin(rad(144)), 0) + h*(c*along(f7, cos(rad(144)), sin(rad(144)), 0) + d*along(f7, 0, 0, 1)), -1*(c*along(f7, cos(rad(144)), sin(rad(144)), 0) + d*along(f7, 0, 0, 1)), along(f7, sin(rad(144)), -cos(rad(144)), 0))"
f10 = "frame(at(f7, h*cos(rad(216)), h*sin(rad(216)), 0) + h*(c*along(f7, cos(rad(216)), sin(rad(216)), 0) + d*along(f7, 0, 0, 1)), -1*(c*along(f7, cos(rad(216)), sin(rad(216)), 0) + d*along(f7, 0, 0, 1)), along(f7, sin(rad(216)), -cos(rad(216)), 0))"
f11 = "frame(at(f7, h*cos(rad(288)), h*sin(rad(288)), 0) + h*(c*along(f7, cos(rad(288)), sin(rad(288)), 0) + d*along(f7, 0, 0, 1)), -1*(c*along(f7, cos(rad(288)), sin(rad(288)), 0) + d*along(f7, 0, 0, 1)), along(f7, sin(rad(288)), -cos(rad(288)), 0))"

[parts]
f0 = [{ sheet = [13.7638192047, -10.0, 13.7638192047, 10.0, -5.2573111212, 16.1803398875, -17.013016167, 0.0] }, { sheet = [13.7638192047, -10.0, -17.013016167, 0.0, -5.2573111212, -16.1803398875, -5.2573111212, -16.1803398875] }]
f1 = [{ sheet = [13.7638192047, -10.0, 13.7638192047, 10.0, -5.2573111212, 16.1803398875, -17.013016167, 0.0] }, { sheet = [13.7638192047, -10.0, -17.013016167, 0.0, -5.2573111212, -16.1803398875, -5.2573111212, -16.1803398875] }]
f2 = [{ sheet = [13.7638192047, -10.0, 13.7638192047, 10.0, -5.2573111212, 16.1803398875, -17.013016167, 0.0] }, { sheet = [13.7638192047, -10.0, -17.013016167, 0.0, -5.2573111212, -16.1803398875, -5.2573111212, -16.1803398875] }]
f3 = [{ sheet = [13.7638192047, -10.0, 13.7638192047, 10.0, -5.2573111212, 16.1803398875, -17.013016167, 0.0] }, { sheet = [13.7638192047, -10.0, -17.013016167, 0.0, -5.2573111212, -16.1803398875, -5.2573111212, -16.1803398875] }]
f4 = [{ sheet = [13.7638192047, -10.0, 13.7638192047, 10.0, -5.2573111212, 16.1803398875, -17.013016167, 0.0] }, { sheet = [13.7638192047, -10.0, -17.013016167, 0.0, -5.2573111212, -16.1803398875, -5.2573111212, -16.1803398875] }]
f5 = [{ sheet = [13.7638192047, -10.0, 13.7638192047, 10.0, -5.2573111212, 16.1803398875, -17.013016167, 0.0] }, { sheet = [13.7638192047, -10.0, -17.013016167, 0.0, -5.2573111212, -16.1803398875, -5.2573111212, -16.1803398875] }]
f6 = [{ sheet = [13.7638192047, -10.0, 13.7638192047, 10.0, -5.2573111212, 16.1803398875, -17.013016167, 0.0] }, { sheet = [13.7638192047, -10.0, -17.013016167, 0.0, -5.2573111212, -16.1803398875, -5.2573111212, -16.1803398875] }]
f7 = [{ sheet = [13.7638192047, -10.0, 13.7638192047, 10.0, -5.2573111212, 16.1803398875, -17.013016167, 0.0] }, { sheet = [13.7638192047, -10.0, -17.013016167, 0.0, -5.2573111212, -16.1803398875, -5.2573111212, -16.1803398875] }]
f8 = [{ sheet = [13.7638192047, -10.0, 13.7638192047, 10.0, -5.2573111212, 16.1803398875, -17.013016167, 0.0] }, { sheet = [13.7638192047, -10.0, -17.013016167, 0.0, -5.2573111212, -16.1803398875, -5.2573111212, -16.1803398875] }]
f9 = [{ sheet = [13.7638192047, -10.0, 13.7638192047, 10.0, -5.2573111212, 16.1803398875, -17.013016167, 0.0] }, { sheet = [13.7638192047, -10.0, -17.013016167, 0.0, -5.2573111212, -16.1803398875, -5.2573111212, -16.1803398875] }]
f10 = [{ sheet = [13.7638192047, -10.0, 13.7638192047, 10.0, -5.2573111212, 16.1803398875, -17.013016167, 0.0] }, { sheet = [13.7638192047, -10.0, -17.013016167, 0.0, -5.2573111212, -16.1803398875, -5.2573111212, -16.1803398875] }]
f11 = [{ sheet = [13.7638192047, -10.0, 13.7638192047, 10.0, -5.2573111212, 16.1803398875, -17.013016167, 0.0] }, { sheet = [13.7638192047, -10.0, -17.013016167, 0.0, -5.2573111212, -16.1803398875, -5.2573111212, -16.1803398875] }]
+++

Twelve rigid faces, `f0` to `f11`, each a flat regular pentagon with sides 20 long. A face's own origin is at its middle, and its own z axis is
square to it. Its edges are numbered 0 to 4: edge $k$ faces the direction $72k°$ of its own frame, anticlockwise from its x axis. So the
middle of edge $k$ is $10/\tan 36°$ from the origin in that direction, and its ends are $10/\sin 36°$ from it, in the directions $72k° - 36°$ and $72k° + 36°$.

They are cut from card in one piece, the net of a dodecahedron, and hinged where they hang together. `f0` lies on the table, $z = 0$, with its own frame
the world's, and is held there. Each other face hangs by its edge 0 from an edge of another:

| face | hangs from | by its edge |
|---|---|---|
| `f1` | `f0` | 0 |
| `f2` | `f0` | 1 |
| `f3` | `f0` | 2 |
| `f4` | `f0` | 3 |
| `f5` | `f0` | 4 |
| `f6` | `f1` | 2 |
| `f7` | `f6` | 3 |
| `f8` | `f7` | 1 |
| `f9` | `f7` | 2 |
| `f10` | `f7` | 3 |
| `f11` | `f7` | 4 |

The net is folded up, toward each face's own positive z, until it closes, and then every other edge meets one of another face too, end to end:

`f1` 4 – `f2` 1, `f1` 1 – `f5` 4, `f1` 3 – `f11` 3, `f2` 4 – `f3` 1, `f2` 3 – `f10` 3, `f2` 2 – `f11` 2, `f3` 4 – `f4` 1, `f3` 3 – `f9` 3, `f3` 2 – `f10` 2, `f4` 4 – `f5` 1, `f4` 3 – `f8` 3, `f4` 2 – `f9` 2, `f5` 3 – `f6` 1, `f5` 2 – `f8` 2, `f6` 2 – `f8` 1, `f6` 4 – `f11` 4, `f8` 4 – `f9` 1, `f9` 4 – `f10` 1, `f10` 4 – `f11` 1.

At the start the net is nearly flat: each of its eleven hinges is folded by 8°. Find where the faces stand when it is closed, with `f0` at the bottom and the rest above it, and
every face's own z axis pointing in.
