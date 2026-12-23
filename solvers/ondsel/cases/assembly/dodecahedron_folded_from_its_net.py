from math import cos, pi, sin, tan

# a face, the edge of it that another hangs from, and that one, by its edge 0
HINGES = ((0, 0, 1), (0, 1, 2), (0, 2, 3), (0, 3, 4), (0, 4, 5), (1, 2, 6),
          (6, 3, 7), (7, 1, 8), (7, 2, 9), (7, 3, 10), (7, 4, 11))
# the other edges that meet when it is closed: a face and an edge of it, and the same again
MEET = ((1, 4, 2, 1), (1, 1, 5, 4), (1, 3, 11, 3), (2, 4, 3, 1), (2, 3, 10, 3), (2, 2, 11, 2), (3, 4, 4, 1),
        (3, 3, 9, 3), (3, 2, 10, 2), (4, 4, 5, 1), (4, 3, 8, 3), (4, 2, 9, 2), (5, 3, 6, 1), (5, 2, 8, 2),
        (6, 2, 8, 1), (6, 4, 11, 4), (8, 4, 9, 1), (9, 4, 10, 1), (10, 4, 11, 1))


def middle(k):
    return 10 / tan(pi / 5) * cos(0.4 * pi * k), 10 / tan(pi / 5) * sin(0.4 * pi * k), 0


def along(k, way=1):
    return -sin(0.4 * pi * k) * way, cos(0.4 * pi * k) * way, 0


def corner(k):
    return tuple(p - 10 * q for p, q in zip(middle(k), along(k)))


def mechanism(m, numbers):
    face = [m.part(f"f{k}") for k in range(12)]
    m.joint("fixed", m.mark(None), m.mark(face[0]))
    for a, k, b in HINGES:
        m.joint("revolute", m.mark(face[a], middle(k), along(k)), m.mark(face[b], middle(0), along(0, -1)))
    for a, i, b, j in MEET:
        m.joint("spherical", m.mark(face[a], corner(i)), m.mark(face[b], corner(j + 1)))
        m.joint("spherical", m.mark(face[a], corner(i + 1)), m.mark(face[b], corner(j)))
