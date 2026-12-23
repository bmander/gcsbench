def mechanism(m, numbers):
    P, Q = m.point("P"), m.point("Q")
    wire = [q - p for p, q in zip(m.at["C"], m.at["D"])]
    m.joint("point_in_line", m.mark(None, m.at["C"], wire), m.mark(Q))
    m.distance(m.mark(P), m.mark(Q), 25)
    # the pointer is on the first wire, and the end is held to it
    m.joint("spherical", m.mark(None, [numbers[k] for k in ("px", "py", "pz")]), m.mark(P))
