Y = (0, 1, 0)


def mechanism(m, numbers):
    arm, stay, elbow, boom, link, head = (
        m.part(p) for p in ("arm", "stay", "elbow", "boom", "link", "head"))

    def hinge(a, at, b, to=(0, 0, 0)):
        m.joint("revolute", m.mark(a, at, Y), m.mark(b, to, Y))

    # on the desk
    hinge(None, (0, 0, 0), arm)
    hinge(None, (-4, 0, 0), stay)
    # the lower parallelogram, and the upper
    hinge(arm, (20, 0, 0), elbow)
    hinge(stay, (20, 0, 0), elbow, (-4, 0, 0))
    hinge(elbow, (0, 0, 0), boom)
    hinge(elbow, (0, 0, 4), link)
    hinge(boom, (20, 0, 0), head)
    hinge(link, (20, 0, 0), head, (0, 0, 4))
    # the bulb is held to the pointer
    pointer = [numbers[k] for k in ("px", "py", "pz")]
    m.joint("spherical", m.mark(None, pointer), m.mark(head, (6, 0, -2)))
