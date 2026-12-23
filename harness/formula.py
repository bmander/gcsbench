"""The formulas a case is written in (SPEC.md, "Formulas"): arithmetic over numbers, points and the
poses of parts. The answers, the numbers sent to a solver and the conditions checked are all written
in it. Standard library only.

A point or a direction is a `Vec`, of two numbers in the plane or three in space; the pose of a part
is a `Pose`, an origin and a unit quaternion. Everything else is a float."""
import ast
import math


class Vec(tuple):
    """A point or a direction: numbers that add, subtract and scale."""
    __slots__ = ()

    def __add__(self, other):
        return Vec(a + b for a, b in zip(self, other, strict=True))

    def __sub__(self, other):
        return Vec(a - b for a, b in zip(self, other, strict=True))

    def __mul__(self, k):
        return Vec(a * float(k) for a in self)

    __rmul__ = __mul__

    def __truediv__(self, k):
        return Vec(a / k for a in self)

    def __neg__(self):
        return Vec(-a for a in self)


class Pose:
    """Where a part stands: its origin, and the unit quaternion (w, x, y, z) that turns it."""
    __slots__ = ("origin", "turn")

    def __init__(self, origin, turn):
        n = math.sqrt(sum(q * q for q in turn))
        if not 0.5 < n < 2:
            raise ValueError("a pose's quaternion is not a unit one")
        self.origin = Vec(origin)
        self.turn = tuple(q / n for q in turn)

    def along(self, v):
        """The direction `v` of the part, as it stands in space."""
        w, x, y, z = self.turn
        t = cross(Vec((x, y, z)), Vec(v)) * 2
        return Vec(v) + t * w + cross(Vec((x, y, z)), t)

    def at(self, p):
        """The point `p` of the part, as it stands in space."""
        return self.origin + self.along(p)

    def numbers(self):
        return [*self.origin, *self.turn]


def cross(a, b):
    if len(a) == 2:
        return a[0] * b[1] - a[1] * b[0]
    return Vec((a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]))


def dot(a, b):
    return sum(x * y for x, y in zip(a, b, strict=True))


def length(a):
    return math.sqrt(dot(a, a))


def unit(a):
    return a / length(a)


def dist(a, b):
    return length(a - b)


def angle(u, v):
    """The angle from `u` to `v` in radians: in the plane signed, anticlockwise positive; in space
    between 0 and pi."""
    c = cross(u, v)
    return math.atan2(c if len(u) == 2 else length(c), dot(u, v))


def off(p, a, b):
    """How far `p` lies from the line through `a` and `b`: in the plane signed, positive to the left
    of the way from `a` to `b`; in space never negative."""
    c = cross(unit(b - a), p - a)
    return c if len(p) == 2 else length(c)


def apex(a, b, ra, rb):
    """The point of the plane `ra` from `a` and `rb` from `b`, to the left of the way from a to b."""
    d = dist(a, b)
    along = (ra * ra - rb * rb + d * d) / (2 * d)
    up = ra * ra - along * along
    if up < 0:
        raise ValueError("no triangle has these sides")
    e = (b - a) / d
    return a + e * along + Vec((-e[1], e[0])) * math.sqrt(up)


def summit(a, b, c, ra, rb, rc):
    """The point in space `ra` from `a`, `rb` from `b` and `rc` from `c`, on the side from which a, b and
    c run anticlockwise."""
    x = unit(b - a)
    z = unit(cross(x, c - a))
    y = cross(z, x)
    d, i, j = dist(a, b), dot(x, c - a), dot(y, c - a)
    u = (ra * ra - rb * rb + d * d) / (2 * d)
    v = (ra * ra - rc * rc + i * i + j * j - 2 * i * u) / (2 * j)
    up = ra * ra - u * u - v * v
    if up < 0:
        raise ValueError("no tetrahedron has these edges")
    return a + x * u + y * v + z * math.sqrt(up)


def meet(a, b, c, d):
    """Where the line through a and b crosses the one through c and d, in the plane."""
    u, v = b - a, d - c
    return a + u * (((c - a)[0] * v[1] - (c - a)[1] * v[0]) / (u[0] * v[1] - u[1] * v[0]))


def turn(v, axis, by):
    """`v` turned about the direction `axis` by the angle `by`, right-handed."""
    k = unit(axis)
    return v * math.cos(by) + cross(k, v) * math.sin(by) + k * (dot(k, v) * (1 - math.cos(by)))


def frame(origin, x, y):
    """The pose of a part whose own x axis runs along `x` and y axis along `y`, both unit."""
    z = cross(x, y)
    if abs(dot(x, y)) > 1e-9 or abs(length(x) - 1) > 1e-9 or abs(length(y) - 1) > 1e-9:
        raise ValueError("a frame's axes are square to one another and of length one")
    m = [[x[i], y[i], z[i]] for i in range(3)]
    # the largest of the four, so that nothing is divided by a small number
    four = [1 + m[0][0] + m[1][1] + m[2][2], 1 + m[0][0] - m[1][1] - m[2][2],
            1 - m[0][0] + m[1][1] - m[2][2], 1 - m[0][0] - m[1][1] + m[2][2]]
    k = four.index(max(four))
    a, b, c = m[2][1] - m[1][2], m[0][2] - m[2][0], m[1][0] - m[0][1]
    d, e, f = m[1][0] + m[0][1], m[0][2] + m[2][0], m[2][1] + m[1][2]
    q = [[four[0], a, b, c], [a, four[1], d, e], [b, d, four[2], f], [c, e, f, four[3]]][k]
    s = 2 * math.sqrt(four[k])
    return Pose(origin, [v / s for v in q])


FUNCTIONS = {
    "sqrt": math.sqrt, "hypot": math.hypot, "abs": abs, "min": min, "max": max,
    "sin": math.sin, "cos": math.cos, "tan": math.tan, "asin": math.asin, "acos": math.acos,
    "atan": math.atan, "atan2": math.atan2, "rad": math.radians, "deg": math.degrees,
    "x": lambda p: p[0], "y": lambda p: p[1], "z": lambda p: p[2],
    "dot": dot, "cross": cross, "len": length, "unit": unit, "dist": dist, "angle": angle,
    "off": off, "apex": apex, "summit": summit, "meet": meet, "turn": turn, "frame": frame,
    "at": lambda part, *p: part.at(p), "along": lambda part, *v: part.along(v),
}
NODES = (ast.Expression, ast.BinOp, ast.UnaryOp, ast.Call, ast.Name, ast.Load, ast.Constant,
         ast.Add, ast.Sub, ast.Mult, ast.Div, ast.Mod, ast.Pow, ast.USub, ast.UAdd, ast.List,
         ast.Tuple)


class _Vectors(ast.NodeTransformer):
    """`[a, b]` in a formula is a point, not a list."""

    def visit_List(self, node):
        self.generic_visit(node)
        return ast.Call(ast.Name("Vec", ast.Load()), [ast.Tuple(node.elts, ast.Load())], [])


_compiled = {}


def _code(text):
    if text not in _compiled:
        tree = ast.parse(text.strip(), mode="eval")
        for node in ast.walk(tree):
            if not isinstance(node, NODES):
                raise ValueError(f"{text!r}: {type(node).__name__} is not allowed in a formula")
            if isinstance(node, ast.Call) and (not isinstance(node.func, ast.Name) or node.keywords
                                               or node.func.id not in FUNCTIONS):
                raise ValueError(f"{text!r}: only {', '.join(FUNCTIONS)} may be called")
            if isinstance(node, ast.Constant) and type(node.value) not in (int, float):
                raise ValueError(f"{text!r}: only numbers are allowed")
        tree = ast.fix_missing_locations(_Vectors().visit(tree))
        _compiled[text] = compile(tree, "<formula>", "eval")
    return _compiled[text]


def names_in(text):
    """The names a formula reads, functions left out."""
    tree = ast.parse(text.strip(), mode="eval")
    called = {id(n.func) for n in ast.walk(tree) if isinstance(n, ast.Call)}
    return {n.id for n in ast.walk(tree) if isinstance(n, ast.Name) and id(n) not in called} - {"pi"}


def evaluate(formula, scope):
    """`formula`, a number, a list of formulas (a point) or text, with the names of `scope` bound."""
    if isinstance(formula, (int, float)):
        return float(formula)
    if isinstance(formula, list):
        return Vec(evaluate(f, scope) for f in formula)
    # functions last: a case may name a point `x` only by shadowing nothing
    return eval(_code(formula), {"__builtins__": {}}, {**scope, **FUNCTIONS, "Vec": Vec,
                                                       "pi": math.pi})


def value(numbers):
    """What a solver's reply gives for one name: one number a number, two or three a point, seven a
    pose (its origin, then its quaternion, w first)."""
    if not isinstance(numbers, list) or not all(
            isinstance(v, (int, float)) and math.isfinite(v) for v in numbers):
        raise ValueError("not a list of finite numbers")
    if len(numbers) == 1:
        return float(numbers[0])
    if len(numbers) in (2, 3):
        return Vec(map(float, numbers))
    if len(numbers) == 7:
        return Pose(numbers[:3], numbers[3:])
    raise ValueError(f"{len(numbers)} numbers: neither a number, a point nor a pose")


def numbers(v):
    """A value as a reply writes it."""
    return [v] if isinstance(v, float) else v.numbers() if isinstance(v, Pose) else list(v)
