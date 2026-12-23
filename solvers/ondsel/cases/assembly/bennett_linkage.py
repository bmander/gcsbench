from math import sqrt

Y = (0, 1, 0)
LEANING = (0, -1 / 2, sqrt(3) / 2)


def mechanism(m, numbers):
    crank, coupler, follower = m.part("crank"), m.part("coupler"), m.part("follower")
    shaft = m.joint("revolute", m.mark(None), m.mark(crank))
    m.turned(shaft, numbers["t"])
    m.joint("revolute", m.mark(crank, (10, 0, 0), LEANING), m.mark(coupler))
    m.joint("revolute", m.mark(coupler, (20, 0, 0), (0, -1, 0)), m.mark(follower))
    m.joint("revolute", m.mark(follower, (10, 0, 0), LEANING), m.mark(None, (-20, 0, 0), Y))
