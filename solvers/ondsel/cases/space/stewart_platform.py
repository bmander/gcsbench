from math import sqrt

LEGS = (("l1", "A", "P"), ("l2", "B", "P"), ("l3", "B", "Q"),
        ("l4", "C", "Q"), ("l5", "C", "R"), ("l6", "A", "R"))
SIDE = 6 * sqrt(3)
# the platform's corners in its own frame, which is at P with Q along x
CORNER = {"P": (0, 0, 0), "Q": (SIDE, 0, 0), "R": (SIDE / 2, SIDE * sqrt(3) / 2, 0)}


def mechanism(m, numbers):
    platform = m.plate("P", "Q", "R")
    for length, foot, corner in LEGS:
        leg = m.bar(foot, corner)
        m.joint("spherical", m.mark(None, m.at[foot]), m.mark(leg))
        m.joint("spherical", m.mark(leg, (numbers[length], 0, 0)), m.mark(platform, CORNER[corner]))
    for corner, at in CORNER.items():
        m.show(corner, platform, at)
