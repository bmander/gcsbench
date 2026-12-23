Y, BACK = (0, 1, 0), (-1, 0, 0)
END = (15, 0, 0)


def mechanism(m, numbers):
    top = m.part("top")
    for n, foot, way in ("1", (10, 0, 0), Y), ("2", (0, 10, 0), BACK):
        lower, upper = m.part(f"lower{n}"), m.part(f"upper{n}")
        m.joint("revolute", m.mark(None, foot, way), m.mark(lower, z=Y))
        m.joint("revolute", m.mark(lower, END, Y), m.mark(upper, z=Y))
        m.joint("revolute", m.mark(upper, END, Y), m.mark(top, foot, way))
    # its origin is held to the pointer
    m.joint("spherical", m.mark(None, [numbers[k] for k in ("px", "py", "pz")]), m.mark(top))
