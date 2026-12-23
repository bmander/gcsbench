def mechanism(m, numbers):
    top = m.mark(m.point("P"))
    for foot, leg in ("A", "l1"), ("B", "l2"), ("C", "l3"):
        m.distance(m.mark(None, m.at[foot]), top, numbers[leg])
