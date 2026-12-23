"""A pyondsel model whose parts are named and posed as the cases name and pose them."""
import math

from pyondsel.asmt_solver import rotation_matrix
from pyondsel.model.asmt_model import AsmtModel
from pyondsel.model.joint import EXTRA_FIELDS, Joint
from pyondsel.model.marker import Marker
from pyondsel.model.motion import Motion
from pyondsel.model.part import Part
from pyondsel.model.simulation import Simulation

# OndselSolver's joint of two points a distance apart. pyondsel has the joint and not its distance, whose
# label, unlike the others, starts small.
EXTRA_FIELDS["sphspherical"] = [("distanceIJ", "distance_ij")]

LEVEL = ((1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0))
Z = (0, 0, 1)


def matrix(q):
    w, x, y, z = q
    return ((1 - 2 * (y * y + z * z), 2 * (x * y - w * z), 2 * (x * z + w * y)),
            (2 * (x * y + w * z), 1 - 2 * (x * x + z * z), 2 * (y * z - w * x)),
            (2 * (x * z - w * y), 2 * (y * z + w * x), 1 - 2 * (x * x + y * y)))


def quaternion(m):
    # from the largest of its four numbers, so that none is found by dividing by nearly nothing
    trace = m[0][0] + m[1][1] + m[2][2]
    squares = [1 + trace] + [1 + 2 * m[i][i] - trace for i in range(3)]
    k = squares.index(max(squares))
    r = 2 * math.sqrt(squares[k])
    skew = [m[2][1] - m[1][2], m[0][2] - m[2][0], m[1][0] - m[0][1]]
    if k == 0:
        return [r / 4, *(s / r for s in skew)]
    i = k - 1
    return [skew[i] / r, *(r / 4 if j == i else (m[i][j] + m[j][i]) / r for j in range(3))]


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def turn(m, v):
    return tuple(sum(a * b for a, b in zip(row, v)) for row in m)


def times(a, b):
    return tuple(zip(*(turn(a, column) for column in zip(*b))))


def facing(z, x=None):
    """The matrix of a marker whose z axis is along `z`, and its x axis along `x` if that is said."""
    def unit(v):
        n = math.sqrt(sum(a * a for a in v))
        return tuple(a / n for a in v)

    z = unit(z)
    y = unit(cross(z, x or min(LEVEL, key=lambda e: abs(sum(a * b for a, b in zip(e, z))))))
    return tuple(zip(cross(y, z), y, z))


class Mechanism:
    def __init__(self, at):
        self.at, self.shown, self.parts, self.marks = at, {}, {}, 0
        self.stands = {}  # how each part the case names was turned when the frame began
        self.model = AsmtModel(name="case")
        self.model.simulation = Simulation(0.0, 1.0, 1)

    def mark(self, part, at=(0, 0, 0), z=Z, x=None):
        """A marker on a part, or on the ground where `part` is None."""
        self.marks += 1
        at, facings = (*map(float, at), *([0.0] * (3 - len(at)))), facing(z, x)
        if part in self.stands:
            at, facings = turn(self.stands[part], at), times(self.stands[part], facings)
        marker = Marker(f"m{self.marks}", at, facings)
        if part is None:
            self.model.add_ground_marker(marker)
            return self.model.ground_path(marker.name)
        self.parts[part].add_marker(marker)
        return self.model.part_path(part, marker.name)

    def part(self, name):
        """A rigid part whose frame the case names.

        OndselSolver gives a part's attitude back as three angles, and rounds the second of them to a
        right angle near one. So its own frame for the part is level where the part stands now, with
        the markers turned to match, and the angles are those of one frame's motion."""
        x, y, z, *q = self.at[name]
        return self.level(name, (x, y, z), matrix(q))

    def level(self, name, at, frame):
        """A part whose frame stands as `frame`: level to OndselSolver, as `part` says why."""
        self.stands[name] = frame
        self.parts[name] = self.model.add_part(Part(name, tuple(map(float, at)), LEVEL))
        return name

    def bar(self, a, b):
        """A bar between two of the case's points, as they stand: a part whose x axis runs along it."""
        name = f"bar{a}{b}"
        start, end = ((*self.at[p], 0.0)[:3] for p in (a, b))
        way = [q - p for p, q in zip(start, end)]
        frame = facing(Z, way)
        if way[2]:
            frame = tuple((z, x, y) for x, y, z in facing(way))
        return self.level(name, start, frame)

    def plate(self, a, b, c):
        """A part through three points as they stand: its origin at the first, its x axis along to the
        second, and the third on the side of positive y."""
        name = f"plate{a}{b}{c}"
        p, q, r = ((*self.at[k], 0.0)[:3] for k in (a, b, c))
        x, y = ([v - u for u, v in zip(p, to)] for to in (q, r))
        return self.level(name, p, facing(cross(x, y), x))

    def carriage(self, name, start, z, x):
        """A part that starts at a point, its z axis along `z` and its x axis near to `x`."""
        name = f"carriage{name}"
        return self.level(name, start, facing(z, x))

    def show(self, point, part, at=(0, 0, 0)):
        """The case's point is this one of a part."""
        self.shown[point] = (part, at)

    def joint(self, kind, i, j, **more):
        name = f"j{len(self.model.joints) + 1}"
        self.model.add_joint(Joint(name, kind, i, j, **more))
        return name

    def point(self, name):
        """A point of the case, as a part that is nowhere but at that point and may turn as it likes."""
        self.show(name, self.level(f"point{name}", (*self.at[name], 0.0)[:3], LEVEL))
        return self.shown[name][0]

    def distance(self, i, j, length):
        """Two markers a distance apart."""
        self.joint("sphspherical", i, j, distance_ij=length)

    def turned(self, joint, angle):
        """A joint held at an angle: its driving motion, at rest."""
        self.model.add_motion(Motion(f"on{joint}", joint, repr(float(angle))))

    def asmt(self):
        return self.model.to_asmt()

    def stood(self, found):
        self.poses = {path.split("/")[-1]: (p.positions[-1], rotation_matrix(p.bryant_angles[-1]))
                      for path, p in found.parts.items()}

    def answer(self, before):
        """Where each thing the case names stands; one that is no part's has not moved."""
        at = {}
        for name, was in before.items():
            if name in self.shown:
                part, p = self.shown[name]
                origin, m = self.poses[part]
                if part in self.stands:
                    m = times(m, self.stands[part])
                at[name] = [o + sum(r * v for r, v in zip(row, p))
                            for o, row in zip(origin, m)][:len(was)]
            elif name in self.poses:
                origin, m = self.poses[name]
                at[name] = [*origin, *quaternion(times(m, self.stands[name]))]
            else:
                at[name] = was
        return at
