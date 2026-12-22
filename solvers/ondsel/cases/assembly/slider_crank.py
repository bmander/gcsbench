X, Z = (1, 0, 0), (0, 0, 1)


def mechanism(m, numbers):
    crank, rod, piston = m.part("crank"), m.part("rod"), m.part("piston")
    shaft = m.joint("revolute", m.mark(None), m.mark(crank))
    m.turned(shaft, numbers["t"])
    m.joint("revolute", m.mark(crank, (10, 0, 0)), m.mark(rod))
    m.joint("revolute", m.mark(rod, (30, 0, 0)), m.mark(piston))
    m.joint("translational", m.mark(None, z=X, x=Z), m.mark(piston, z=X, x=Z))
