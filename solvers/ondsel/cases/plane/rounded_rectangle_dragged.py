X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)


def mechanism(m, numbers):
    K, L, M, N = (m.carriage(p, (*m.at[p], 0), Z, X) for p in "KLMN")

    def side(a, b, way):
        m.joint("translational", m.mark(a, z=way, x=Z), m.mark(b, z=way, x=Z))

    # each corner is rigid, and each side a slide from one to the next
    m.joint("fixed", m.mark(None), m.mark(K))
    side(K, L, X)
    side(L, M, Y)
    side(M, N, X)
    side(N, K, Y)
    # the corner is held to the pointer
    m.joint("spherical", m.mark(None, (numbers["px"], numbers["py"])), m.mark(M))
    for corner, first, second in ((K, "H", "A"), (L, "B", "C"), (M, "D", "E"), (N, "F", "G")):
        m.show(corner[-1], corner)
        for end in (first, second):
            m.show(end, corner, {"H": (-5, 0, 0), "G": (-5, 0, 0), "A": (0, -5, 0), "B": (0, -5, 0),
                                 "C": (5, 0, 0), "D": (5, 0, 0), "E": (0, 5, 0), "F": (0, 5, 0)}[end])
