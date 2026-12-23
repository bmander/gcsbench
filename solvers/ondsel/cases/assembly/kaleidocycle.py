X = (1, 0, 0)


def mechanism(m, numbers):
    links = [m.part(f"link{n}") for n in range(1, 7)]
    m.joint("fixed", m.mark(None), m.mark(links[0]))
    for i, link in enumerate(links):
        far = (0, 1 if i % 2 else -1, 0)
        # a hinge turns about its markers' z axis, from one's x axis to the other's
        hinge = m.joint("revolute", m.mark(link, (10, 0, 0), far, X), m.mark(links[(i + 1) % 6], x=X))
        if i == 0:
            m.turned(hinge, numbers["t"])
