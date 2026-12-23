Y, Z = (0, 1, 0), (0, 0, 1)
PULLEYS = {"O": "FA", "P": "BC", "Q": "DE"}


def mechanism(m, numbers):
    # each radius that meets a run is a bar turning about its center, and the run a slide square to both
    radius = {"O": 10, "P": numbers["r"], "Q": 6}
    ends = {}
    for center, touches in PULLEYS.items():
        for point in touches:
            bar = m.bar(center, point)
            at = (radius[center], 0, 0)
            m.joint("revolute", m.mark(None, m.at[center]), m.mark(bar))
            m.show(point, bar, at)
            ends[point] = m.mark(bar, at, Y, Z)
    for a, b in ("AB", "CD", "EF"):
        m.joint("translational", ends[a], ends[b])
