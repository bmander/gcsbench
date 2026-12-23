from math import cos, pi, sin

from mechanism import turn


def mechanism(m, numbers):
    sun, carrier = m.part("sun"), m.part("carrier")
    shaft = m.joint("revolute", m.mark(None), m.mark(sun))
    m.turned(shaft, numbers["t"])
    m.joint("revolute", m.mark(None), m.mark(carrier))
    for i in range(3):
        planet = m.part(f"p{i + 1}")
        m.joint("revolute", m.mark(carrier, (36 * cos(i * 2 * pi / 3), 36 * sin(i * 2 * pi / 3), 0)), m.mark(planet))
        m.joint("gear", meshed(m, sun), meshed(m, planet), radius_i=20, radius_j=16)
        # the ring has its teeth on the inside
        m.joint("gear", meshed(m, planet), meshed(m, None), radius_i=16, radius_j=-52)


def meshed(m, part):
    """A gear's marker, along the world's axes where the gear stands: the teeth stay in the mesh they are in."""
    x = (1, 0, 0) if part is None else turn(tuple(zip(*m.stands[part])), (1, 0, 0))
    return m.mark(part, x=x)
