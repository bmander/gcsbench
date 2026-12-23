X, Y = (1, 0, 0), (0, 1, 0)


def mechanism(m, numbers):
    m.at["O"] = [0, 0]
    # no symmetry: a crosspiece slides along the body, square to it, with a wing's point on either side
    body = m.bar("O", "M")
    m.joint("revolute", m.mark(None), m.mark(body))
    for root, at, (right, left), length in ("M", 40, "AB", 30), ("O", 0, "CD", 32):
        middle = [(a + b) / 2 for a, b in zip(m.at[right], m.at[left])]
        cross = m.carriage(right + left, (*middle, 0), (0, 0, 1), (*m.at["M"], 0))
        m.joint("translational", m.mark(body, z=X, x=Y), m.mark(cross, z=X, x=Y))
        for tip in right, left:
            wing = m.bar(root, tip)
            m.joint("revolute", m.mark(body, (at, 0)), m.mark(wing))
            m.joint("point_in_line", m.mark(cross, z=Y), m.mark(wing, (length, 0)))
            m.show(tip, wing, (length, 0, 0))
    m.distance(m.mark("barMA", (30, 0)), m.mark("barOC", (32, 0)), 28)
    # the tip is pinned to the pointer
    m.joint("revolute", m.mark(None, (numbers["px"], numbers["py"])), m.mark("barMA", (30, 0)))
    m.show("M", body, (40, 0, 0))
