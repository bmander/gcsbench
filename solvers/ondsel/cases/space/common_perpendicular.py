X = (1, 0, 0)


def mechanism(m, numbers):
    A, B, C, D, P, Q = (m.at[p] for p in "ABCDPQ")
    across = [q - p for p, q in zip(P, Q)]
    pins = []
    for name, start, a, b in ("P", P, A, B), ("Q", Q, C, D):
        # a carriage that slides and turns on the line, with a pin square to it
        line = [v - u for u, v in zip(a, b)]
        carriage = m.carriage(name, start, line, across)
        m.joint("cylindrical", m.mark(None, a, line), m.mark(carriage))
        pins.append(m.mark(carriage, z=X))
        m.show(name, carriage)
    # and the two pins on one line
    m.joint("cylindrical", *pins)
