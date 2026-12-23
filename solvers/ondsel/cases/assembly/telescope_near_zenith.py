X, Y = (1, 0, 0), (0, 1, 0)


def mechanism(m, numbers):
    fork, tube = m.part("fork"), m.part("tube")
    m.joint("revolute", m.mark(None), m.mark(fork))
    m.joint("revolute", m.mark(fork, (0, 0, 10), Y), m.mark(tube, z=Y))
    star = [numbers[k] for k in ("ux", "uy", "uz")]
    m.joint("parallel_axes", m.mark(None, z=star), m.mark(tube, z=X))
