def mechanism(m, numbers):
    upper, lower = m.bar("O", "E"), m.bar("E", "T")
    m.joint("revolute", m.mark(None), m.mark(upper))
    m.joint("revolute", m.mark(upper, (30, 0)), m.mark(lower))
    # the tip is pinned to the pointer
    m.joint("revolute", m.mark(None, (numbers["px"], numbers["py"])), m.mark(lower, (20, 0)))
    m.show("E", lower)
    m.show("T", lower, (20, 0, 0))
