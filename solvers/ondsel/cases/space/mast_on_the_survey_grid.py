def mechanism(m, numbers):
    corner = m.at["P0"]
    P = [m.point(f"P{i}") for i in range(11)]
    m.joint("fixed", m.mark(None, corner), m.mark(P[0]))
    m.joint("point_in_line", m.mark(None, corner, z=(1, 0, 0)), m.mark(P[1]))
    m.joint("point_in_plane", m.mark(None, corner), m.mark(P[2]))
    for on, length in ((1, 10), (2, 10), (3, numbers["w"])):
        for p, q in zip(P, P[on:]):
            m.distance(m.mark(p), m.mark(q), length)
