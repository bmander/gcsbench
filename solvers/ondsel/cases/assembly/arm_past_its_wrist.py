X, Y = (1, 0, 0), (0, 1, 0)


def mechanism(m, numbers):
    turret, upper, fore, roll, pitch, tool = (
        m.part(p) for p in ("turret", "upper", "fore", "roll", "pitch", "tool"))
    m.joint("revolute", m.mark(None), m.mark(turret))
    m.joint("revolute", m.mark(turret, (0, 0, 40), Y), m.mark(upper, z=Y))
    m.joint("revolute", m.mark(upper, (50, 0, 0), Y), m.mark(fore, z=Y))
    m.joint("revolute", m.mark(fore, (50, 0, 0), X), m.mark(roll, z=X))
    m.joint("revolute", m.mark(roll, z=Y), m.mark(pitch, z=Y))
    m.joint("revolute", m.mark(pitch, z=X), m.mark(tool, z=X))
    # the tool, carried without being turned
    m.joint("fixed", m.mark(None, (80, numbers["py"], 44), Y, (0.8, 0, -0.6)), m.mark(tool, z=Y, x=X))
