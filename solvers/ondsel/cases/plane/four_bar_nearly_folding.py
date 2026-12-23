def mechanism(m, numbers):
    crank, coupler, rocker = m.bar("A", "B"), m.bar("B", "C"), m.bar("D", "C")
    shaft = m.joint("revolute", m.mark(None), m.mark(crank))
    m.turned(shaft, numbers["t"])
    m.joint("revolute", m.mark(crank, (10, 0)), m.mark(coupler))
    m.joint("revolute", m.mark(coupler, (35, 0)), m.mark(rocker, (15.005, 0)))
    m.joint("revolute", m.mark(None, m.at["D"]), m.mark(rocker))
    m.show("B", coupler)
    m.show("C", rocker, (15.005, 0, 0))
