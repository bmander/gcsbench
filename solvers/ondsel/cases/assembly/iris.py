from math import cos, pi, sin


def mechanism(m, numbers):
    drive = m.part("drive")
    m.turned(m.joint("revolute", m.mark(None), m.mark(drive)), numbers["t"])
    for i in range(6):
        way = (cos(i * pi / 3), sin(i * pi / 3), 0)
        blade = m.part(f"b{i + 1}")
        m.joint("revolute", m.mark(None, [50 * v for v in way]), m.mark(blade))
        # the pin in its slot
        m.joint("point_in_line", m.mark(drive, z=way), m.mark(blade, (30, 0, 0)))
