Z, Y, X = (0, 0, 1), (0, 1, 0), (1, 0, 0)


def mechanism(m, numbers):
    # each square's own frame has its origin at its left corner and its x axis along to the right one
    half = 50 ** 0.5
    plates = {}
    for r in range(10):
        for c in range(10):
            left, top = f"A{11 * r + c}", f"B{10 * r + c + 10}"
            right, bottom = f"A{11 * r + c + 1}", f"B{10 * r + c}"
            plate = plates[r, c] = m.plate(left, right, top)
            for name, at in ((left, (0, 0)), (right, (2 * half, 0)), (top, (half, half)), (bottom, (half, -half))):
                if name not in m.shown:
                    m.show(name, plate, at)
    corner = {"left": (0, 0), "right": (2 * half, 0), "top": (half, half), "bottom": (half, -half)}
    m.joint("revolute", m.mark(None), m.mark(plates[0, 0]))
    for r in range(10):
        for c in range(10):
            if c:
                m.joint("revolute", m.mark(plates[r, c - 1], corner["right"]), m.mark(plates[r, c], corner["left"]))
            if r:
                m.joint("revolute", m.mark(plates[r - 1, c], corner["top"]), m.mark(plates[r, c], corner["bottom"]))
    m.joint("point_in_plane", m.mark(None, z=Y), m.mark(plates[0, 1], corner["right"]))
    m.joint("point_in_plane", m.mark(None, (numbers["w"], 0, 0), z=X), m.mark(plates[0, 1], corner["right"]))
