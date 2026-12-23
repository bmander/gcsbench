X, Y = (1, 0, 0), (0, 1, 0)


def mechanism(m, numbers):
    # each link hangs along the pull in it. The pulls are drawn beside the chain, from one point to places a link's
    # weight apart up a line: the pull has the same way across at every link, and one weight more up with each
    m.at["pole"] = [-10, -80]
    pole = m.point("pole")
    m.joint("planar", m.mark(None), m.mark(pole))
    last, reach = None, 0
    for k in range(20):
        link = m.bar(f"P{k}", f"P{k + 1}")
        m.joint("revolute", m.mark(last, (reach, 0, 0)), m.mark(link))
        m.show(f"P{k}", link)
        up = (0, -100 + 10 * k)
        m.at[f"up{k}"] = list(up)
        pull = m.bar("pole", f"up{k}")
        m.joint("revolute", m.mark(pole), m.mark(pull))
        m.joint("point_in_plane", m.mark(pull, z=Y), m.mark(None, up))
        m.joint("perpendicular", m.mark(link, z=Y), m.mark(pull, z=X))
        last, reach = link, 10
    end = m.at["P20"]
    m.joint("point_in_line", m.mark(None, end), m.mark(last, (10, 0, 0)))
