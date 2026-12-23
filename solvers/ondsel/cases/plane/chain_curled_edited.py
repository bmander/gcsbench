def mechanism(m, numbers):
    links = [m.bar(f"P{i}", f"P{i + 1}") for i in range(12)]
    m.joint("fixed", m.mark(None), m.mark(links[0]))
    m.show("P0", links[0])
    for i, link in enumerate(links):
        m.show(f"P{i + 1}", link, (10, 0, 0))
        if i:
            m.turned(m.joint("revolute", m.mark(links[i - 1], (10, 0)), m.mark(link)), numbers["a"])
