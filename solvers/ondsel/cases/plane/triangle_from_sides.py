def mechanism(m, numbers):
    AB, AC, BC = m.bar("A", "B"), m.bar("A", "C"), m.bar("B", "C")
    m.joint("fixed", m.mark(None), m.mark(AB))
    m.joint("revolute", m.mark(None), m.mark(AC))
    m.joint("revolute", m.mark(AB, (14, 0)), m.mark(BC))
    m.joint("revolute", m.mark(AC, (13, 0)), m.mark(BC, (15, 0)))
    m.show("B", BC)
    m.show("C", AC, (13, 0, 0))
