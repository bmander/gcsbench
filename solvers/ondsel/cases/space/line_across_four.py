HELD = {"P": "AB", "Q": "CD", "R": "EF", "S": "GH"}


def mechanism(m, numbers):
    # the fifth line is the z axis of a part, and each crossing a point on it and on its own line
    way = [q - p for p, q in zip(m.at["P"], m.at["Q"])]
    across = m.carriage("across", m.at["P"], way, (0, 1, 0))
    for crossing, (a, b) in HELD.items():
        line = [q - p for p, q in zip(m.at[a], m.at[b])]
        ball = m.point(crossing)
        m.joint("point_in_line", m.mark(None, m.at[a], line), m.mark(ball))
        m.joint("point_in_line", m.mark(across), m.mark(ball))
