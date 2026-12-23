"""Points and directions: numbers that add, subtract and scale."""
import math


class Vec(tuple):
    """A point or a direction: numbers that add, subtract and scale."""
    __slots__ = ()

    def __add__(self, other):
        return Vec(a + b for a, b in zip(self, other, strict=True))

    def __sub__(self, other):
        return Vec(a - b for a, b in zip(self, other, strict=True))

    def __mul__(self, k):
        return Vec(a * float(k) for a in self)

    __rmul__ = __mul__

    def __truediv__(self, k):
        return Vec(a / k for a in self)

    def __neg__(self):
        return Vec(-a for a in self)


def cross(a, b):
    if len(a) == 2:
        return a[0] * b[1] - a[1] * b[0]
    return Vec((a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]))


def dot(a, b):
    return sum(x * y for x, y in zip(a, b, strict=True))


def length(a):
    return math.sqrt(dot(a, a))


def unit(a):
    return a / length(a)
