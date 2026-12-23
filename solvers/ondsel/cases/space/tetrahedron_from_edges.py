def mechanism(m, numbers):
    A, B, C, P = (m.point(p) for p in "ABCP")
    m.joint("fixed", m.mark(None), m.mark(A))
    m.joint("point_in_line", m.mark(None, z=(1, 0, 0)), m.mark(B))
    m.joint("point_in_plane", m.mark(None), m.mark(C))
    for a, b, length in ((A, B, 8), (A, C, 6), (B, C, 10), (A, P, 7), (B, P, 9), (C, P, 7)):
        m.distance(m.mark(a), m.mark(b), length)
