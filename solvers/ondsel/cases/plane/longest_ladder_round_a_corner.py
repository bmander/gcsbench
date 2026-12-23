X, Y = (1, 0, 0), (0, 1, 0)


def mechanism(m, numbers):
    # each end is a slip of its own that slides, and the ladder a line that runs through both and past the corner
    a, b = m.point("A"), m.point("B")
    m.joint("translational", m.mark(None, z=X), m.mark(a, z=X))
    m.joint("translational", m.mark(None, z=Y), m.mark(b, z=Y))
    ladder = m.bar("A", "B")
    m.joint("revolute", m.mark(a), m.mark(ladder))
    m.joint("point_in_plane", m.mark(ladder, z=Y), m.mark(b))
    corner = m.mark(None, (27, 64, 0))
    m.joint("point_in_plane", m.mark(ladder, z=Y), corner)

    # as it slides it turns about the point straight in from both its ends; it is shortest where the way there from the
    # corner is square to it
    m.at["center"] = [m.at["A"][0], m.at["B"][1]]
    center = m.point("center")
    m.joint("translational", m.mark(a, z=Y), m.mark(center, z=Y))
    m.joint("point_in_plane", m.mark(b, z=Y), m.mark(center))
    square = m.level("square", (27, 64, 0), m.stands[ladder])
    m.joint("translational", m.mark(ladder, z=X), m.mark(square, z=X))
    m.joint("point_in_plane", m.mark(square, z=X), corner)
    m.joint("point_in_plane", m.mark(square, z=X), m.mark(center))
