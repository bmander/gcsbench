def mechanism(m, numbers):
    # the two triangles are rigid plates, and the other rods bars
    crank, upper, lower = m.bar("O", "A"), m.bar("A", "C"), m.bar("A", "D")
    hip, foot = m.plate("B", "C", "E"), m.plate("D", "F", "G")
    rear, down = m.bar("B", "D"), m.bar("E", "F")
    E, G = third(41.5, 40.1, 55.8), third(36.7, 49, 65.7)

    def pin(a, at, b, to=0):
        m.joint("revolute", m.mark(a, at if isinstance(at, tuple) else (at, 0)), m.mark(b, (to, 0)))

    shaft = m.joint("revolute", m.mark(None), m.mark(crank))
    m.turned(shaft, numbers["t"])
    pin(None, tuple(m.at["B"]), hip)
    pin(None, tuple(m.at["B"]), rear)
    pin(crank, 15, upper)
    pin(crank, 15, lower)
    pin(hip, 41.5, upper, 50)
    pin(rear, 39.3, lower, 61.9)
    pin(rear, 39.3, foot)
    pin(hip, E, down)
    pin(foot, 36.7, down, 39.4)
    m.show("A", crank, (15, 0, 0))
    m.show("C", hip, (41.5, 0, 0))
    m.show("E", hip, (*E, 0))
    m.show("D", foot)
    m.show("F", foot, (36.7, 0, 0))
    m.show("G", foot, (*G, 0))


def third(ab, ac, bc):
    """The third corner of a triangle in the frame of its plate."""
    x = (ab**2 + ac**2 - bc**2) / (2 * ab)
    return x, (ac**2 - x**2) ** 0.5
