def mechanism(m, numbers):
    # the triangles on the bottom chord are rigid: fifty plates pinned one to the next, and the top rods
    plates = [m.plate(f"P{i}", f"P{i + 2}", f"P{i + 1}") for i in range(0, 100, 2)]
    right, top = (10, 0, 0), (5, 75**0.5, 0)
    m.joint("fixed", m.mark(None), m.mark(plates[0]))
    m.show("P0", plates[0])
    for i, plate in enumerate(plates):
        m.show(f"P{2 * i + 1}", plate, top)
        m.show(f"P{2 * i + 2}", plate, right)
    for a, b in zip(plates, plates[1:]):
        m.joint("revolute", m.mark(a, right), m.mark(b))
        m.distance(m.mark(a, top), m.mark(b, top), numbers["w"])
