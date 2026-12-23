from math import hypot

X = (1, 0, 0)


def mechanism(m, numbers):
    # its gears are round. Where two equal ellipses that roll about their foci touch, each is the other's mirror
    # image in the tangent there: the shaft of either is opposite the other's free focus
    m.at.update(O1=[0, 0], O2=[100, 0])
    first, second = m.bar("O1", "F1"), m.bar("O2", "F2")
    m.turned(m.joint("revolute", m.mark(None), m.mark(first)), numbers["t"])
    m.joint("revolute", m.mark(None, (100, 0)), m.mark(second))
    m.show("F1", first, (60, 0, 0))
    m.show("F2", second, (60, 0, 0))

    # the tangent is a line that slides on the shafts' where they touch
    (ax, ay), (bx, by) = m.at["F1"], m.at["O2"]
    tangent = m.carriage("tangent", (*m.at["T"], 0), (0, 0, 1), (ay - by, bx - ax, 0))
    m.joint("point_in_line", m.mark(None, z=X), m.mark(tangent))
    m.show("T", tangent)
    # two points are opposite each other in it where they are two corners of a rhombus of bars, and it runs
    # through the other two
    opposite(m, tangent, "F1", m.mark(first, (60, 0)), "O2", m.mark(None, (100, 0)))
    opposite(m, tangent, "F2", m.mark(second, (60, 0)), "O1", m.mark(None))


def opposite(m, tangent, a, on_a, b, on_b):
    (ax, ay), (bx, by) = m.at[a], m.at[b]
    half = hypot(bx - ax, by - ay) / 2
    up = (100**2 - half**2) ** 0.5
    for side in up, -up:
        corner = f"{a}{side > 0}"
        m.at[corner] = [(ax + bx) / 2 + side * (ay - by) / half / 2, (ay + by) / 2 + side * (bx - ax) / half / 2]
        here, there = m.bar(a, corner), m.bar(b, corner)
        m.joint("revolute", on_a, m.mark(here))
        m.joint("revolute", on_b, m.mark(there))
        m.joint("revolute", m.mark(here, (100, 0)), m.mark(there, (100, 0)))
        m.joint("point_in_line", m.mark(tangent, z=X), m.mark(here, (100, 0)))
