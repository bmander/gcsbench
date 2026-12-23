X, Y = (1, 0, 0), (0, 1, 0)


def mechanism(m, numbers):
    # the bar, its own x axis from V to the pen
    bar = m.bar("V", "T")
    m.joint("point_in_line", m.mark(None, z=X), m.mark(bar, (20, 0)))
    m.joint("point_in_line", m.mark(None, z=Y), m.mark(bar))
    # the pen is pinned to the pointer
    m.joint("revolute", m.mark(None, (numbers["px"], numbers["py"])), m.mark(bar, (35, 0)))
    m.show("V", bar)
    m.show("U", bar, (20, 0, 0))
    m.show("T", bar, (35, 0, 0))
