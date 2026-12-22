import math

X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)


def mechanism(m, numbers):
    a = math.radians(35)
    centre = (0, 0, 0)
    driver, spider, driven = m.part("input"), m.part("spider"), m.part("output")
    # a hinge turns about its markers' z axis, from one's x axis to the other's
    bearing = m.joint("revolute", m.mark(None, centre, X, Y), m.mark(driver, centre, X, Y))
    m.turned(bearing, numbers["t"])
    m.joint("revolute", m.mark(driver, centre, Y), m.mark(spider, centre, X))
    m.joint("revolute", m.mark(spider, centre, Y), m.mark(driven, centre, Y))
    m.joint("revolute", m.mark(None, centre, (math.cos(a), math.sin(a), 0)), m.mark(driven, centre, X))
