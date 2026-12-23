from math import sqrt

X = (1, 0, 0)


def mechanism(m, numbers):
    f = [m.part(f"f{k}") for k in range(36)]
    up = 10 * sqrt(3)
    m.joint("spherical", m.mark(None), m.mark(f[0]))
    m.joint("point_in_line", m.mark(None, z=X), m.mark(f[5], (20, 0, 0)))
    m.joint("point_in_plane", m.mark(None, (numbers["w"], 0, 0), z=X), m.mark(f[5], (20, 0, 0)))
    m.joint("point_in_plane", m.mark(None), m.mark(f[24]))
    for k in range(36):
        lean = -10 if k % 2 else 10
        # a hinge is along its markers' z axes
        if k % 6 < 5:
            m.joint("revolute", m.mark(f[k], (20, 0, 0), (lean, up, 0)), m.mark(f[k + 1], (0, 0, 0), (-lean, up, 0)))
        if k < 30:
            m.joint("revolute", m.mark(f[k], (lean, up, 0), X), m.mark(f[k + 6], (0, 0, 0), X))
