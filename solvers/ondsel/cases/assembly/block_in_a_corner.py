X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)


def mechanism(m, numbers):
    block = m.part("block")
    # a planar joint: the two markers' xy planes are one plane, and their z axes agree
    for normal in X, Y, Z:
        m.joint("planar", m.mark(None, z=normal), m.mark(block, z=normal))
