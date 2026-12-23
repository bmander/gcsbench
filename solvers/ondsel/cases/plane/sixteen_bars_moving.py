X, Y = (1, 0, 0), (0, 1, 0)
SQUARES = ((881, 3281, 6161, 3761), (3281, 881, 3761, 6161), (6161, 3761, 881, 3281), (3761, 6161, 3281, 881))


def mechanism(m, numbers):
    # each pin is a slip of its own that slides on the ground, and each bar a distance between two
    A, B = ([m.point(f"{row}{i}") for i in range(4)] for row in "AB")
    for pin in A[1:] + B:
        m.joint("planar", m.mark(None), m.mark(pin))
    m.joint("fixed", m.mark(None), m.mark(A[0]))
    m.joint("point_in_plane", m.mark(None, z=Y), m.mark(A[1]))
    m.joint("point_in_plane", m.mark(None, (numbers["w"], 0, 0), z=X), m.mark(A[1]))
    for a, row in zip(A, SQUARES):
        for b, square in zip(B, row):
            m.distance(m.mark(a), m.mark(b), square ** 0.5)
