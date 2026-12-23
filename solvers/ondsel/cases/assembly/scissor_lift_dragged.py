X, Y = (1, 0, 0), (0, 1, 0)
LEFT, RIGHT = (-10, 0, 0), (10, 0, 0)


def mechanism(m, numbers):
    up = [m.part(f"up{n}") for n in (1, 2, 3, 4)]
    down = [m.part(f"down{n}") for n in (1, 2, 3, 4)]
    platform = m.part("platform")

    def hinge(a, at, b, to=(0, 0, 0)):
        m.joint("revolute", m.mark(a, at, Y), m.mark(b, to, Y))

    # on the ground
    hinge(None, (0, 0, 0), up[0], LEFT)
    m.joint("point_in_line", m.mark(None, z=X), m.mark(down[0], RIGHT))
    # each pair hinged at its middle, and to the pair below
    for i in range(4):
        hinge(up[i], (0, 0, 0), down[i])
        if i:
            hinge(down[i - 1], LEFT, up[i], LEFT)
            hinge(up[i - 1], RIGHT, down[i], RIGHT)
    # the platform
    hinge(down[3], LEFT, platform)
    m.joint("point_in_line", m.mark(platform, z=X), m.mark(up[3], RIGHT))
    # its point is held to the pointer
    pointer = [numbers[k] for k in ("px", "py", "pz")]
    m.joint("spherical", m.mark(None, pointer), m.mark(platform, (10, 0, 1)))
