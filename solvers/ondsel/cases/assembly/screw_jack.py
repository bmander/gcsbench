from math import pi

X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)


def mechanism(m, numbers):
    screw, right, left, head = (m.part(p) for p in ("screw", "right", "left", "head"))
    t = numbers["t"]
    for nut, out in (right, 1), (left, -1):
        m.joint("no_rotation", m.mark(None), m.mark(nut))
        # where the thread has the nut when the screw has turned so far
        along = out * (52 - 10 * t / (2 * pi))
        thread = m.joint("revolute", m.mark(nut, z=X, x=Y), m.mark(screw, (along, 0, 0), z=X, x=Y))
        if nut == right:
            m.turned(thread, t)
        m.distance(m.mark(None), m.mark(nut), 60)
        m.distance(m.mark(nut), m.mark(head), 60)
    m.joint("point_in_plane", m.mark(None, z=Y), m.mark(right))
    m.joint("translational", m.mark(None), m.mark(head))
