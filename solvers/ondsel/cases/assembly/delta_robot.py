from math import cos, pi, sin

Y = (0, 1, 0)


def mechanism(m, numbers):
    platform = m.part("platform")
    for i in range(3):
        x, y = cos(i * 2 * pi / 3), sin(i * 2 * pi / 3)
        arm = m.part(f"arm{i + 1}")
        # a hinge turns about its markers' z axis, from one's x axis to the other's
        shaft = m.joint("revolute", m.mark(None, (10 * x, 10 * y, 0), (-y, x, 0), (x, y, 0)),
                        m.mark(arm, z=Y, x=(1, 0, 0)))
        m.turned(shaft, numbers[f"t{i + 1}"])
        for side in 2, -2:
            m.distance(m.mark(arm, (8, side, 0)),
                       m.mark(platform, (4 * x - side * y, 4 * y + side * x, 0)), 20)
