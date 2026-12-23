"""Curves and surfaces for the formulas (SPEC.md, "Curves and surfaces"): non-uniform rational B-splines,
their derivatives, the place on one nearest to a point, and what is measured there. Standard library
only, and none of it any solver's.

A curve is a degree, a list of knots, and poles with weights; a surface is the same twice over. A point's
place on one is not among the things a case asks for, so everything measured at a point is measured at the
nearest place of the curve or the surface, and a condition says besides that the point is there."""
import math

from vectors import Vec, cross, dot, length, unit


class Spline:
    """Poles of any number of coordinates over one parameter, with no weights."""

    def __init__(self, degree, knots, poles):
        self.degree, self.knots, self.poles = degree, knots, poles
        self.slope = None

    def derivative(self):
        """The spline whose values are this one's rates."""
        if self.slope is None:
            p, k, c = self.degree, self.knots, self.poles
            if p == 0:
                self.slope = Spline(0, k, [tuple(0.0 for _ in c[0])] * len(c))
            else:
                self.slope = Spline(p - 1, k[1:-1], [
                    tuple(p * (b - a) / (k[i + p + 1] - k[i + 1]) if k[i + p + 1] > k[i + 1] else 0.0
                          for a, b in zip(c[i], c[i + 1])) for i in range(len(c) - 1)])
        return self.slope

    def at(self, t):
        p, k = self.degree, self.knots
        i = p
        while i < len(self.poles) - 1 and t >= k[i + 1]:
            i += 1
        d = [self.poles[i - p + j] for j in range(p + 1)]
        for r in range(1, p + 1):
            for j in range(p, r - 1, -1):
                a, b = k[i - p + j], k[i + 1 + j - r]
                w = (t - a) / (b - a)
                d[j] = tuple((1 - w) * x + w * y for x, y in zip(d[j - 1], d[j]))
        return d[p]


def checked(degree, knots, count):
    if len(knots) != count + degree + 1 or sorted(knots) != knots:
        raise ValueError(f"{count} poles of degree {degree} take {count + degree + 1} knots, in order")
    if len(set(knots[:degree + 1])) > 1 or len(set(knots[-degree - 1:])) > 1:
        raise ValueError("the first knots are all one, and so are the last: the curve starts at a pole")


def grid(knots, count):
    """`count` places to each stretch between knots, and the last one."""
    ks = sorted(set(knots))
    return [a + (b - a) * i / count for a, b in zip(ks, ks[1:]) for i in range(count)] + [ks[-1]]


def clamped(degree, count):
    """The knots a shape has if it does not say: evenly spaced from 0 to 1, the ends repeated."""
    inside = count - degree
    return [0.0] * degree + [i / inside for i in range(inside + 1)] + [1.0] * degree


class Curve:
    def __init__(self, degree, knots, poles, weights):
        checked(degree, knots, len(poles))
        self.spline = Spline(degree, knots, [(*(x * w for x in p), w) for p, w in zip(poles, weights)])
        self.breaks = sorted(set(knots))
        self.closed = length(Vec(poles[0]) - Vec(poles[-1])) < 1e-12
        self.seeds = None

    def rates(self, t, order):
        """The point at `t` and its first rates, up to `order`."""
        whole, spline = [], self.spline
        for _ in range(order + 1):
            whole.append(spline.at(t))
            spline = spline.derivative()
        out = []
        for k, (*a, _) in enumerate(whole):
            v = Vec(a)
            for i in range(1, k + 1):
                v = v - out[k - i] * (math.comb(k, i) * whole[i][-1])
            out.append(v / whole[0][-1])
        return out

    def point(self, t):
        return self.rates(t, 0)[0]

    def place(self, p):
        """The parameter of the point of the curve nearest to `p`."""
        first, last = self.breaks[0], self.breaks[-1]
        if self.seeds is None:
            self.seeds = [(t, self.point(t)) for t in grid(self.breaks, 24)]
        t = min(self.seeds, key=lambda seed: math.dist(seed[1], p))[0]
        for _ in range(50):
            c, d, e = self.rates(t, 2)
            slope = dot(d, d) + dot(c - p, e)
            step = dot(c - p, d) / (slope if slope > 0 else dot(d, d))
            was, t = t, t - step
            if self.closed:
                t = first + (t - first) % (last - first)
            t = min(last, max(first, t))
            if abs(t - was) < 1e-15 * (last - first):
                break
        return t


class Surface:
    """`poles[i][j]` is the i-th along u and the j-th along v."""

    def __init__(self, degrees, knots, poles, weights):
        (self.p, self.q), (self.ku, self.kv) = degrees, knots
        checked(self.p, self.ku, len(poles))
        for row in poles:
            checked(self.q, self.kv, len(row))
        self.rows = [Spline(self.q, self.kv, [(*(x * w for x in p), w) for p, w in zip(row, ws)])
                     for row, ws in zip(poles, weights)]
        self.closed = [all(length(Vec(a) - Vec(b)) < 1e-12 for a, b in zip(poles[0], poles[-1])),
                       all(length(Vec(row[0]) - Vec(row[-1])) < 1e-12 for row in poles)]
        self.seeds = None

    def rates(self, u, v, order):
        """`out[i][j]`, the rate i times along u and j times along v, for i + j up to `order`."""
        whole, rows = {}, self.rows
        for j in range(order + 1):
            along = Spline(self.p, self.ku, [r.at(v) for r in rows])
            for i in range(order + 1 - j):
                whole[i, j] = along.at(u)
                along = along.derivative()
            rows = [r.derivative() for r in rows]
        out = {}
        for k, m in sorted(whole, key=sum):
            a = Vec(whole[k, m][:-1])
            for i in range(k + 1):
                for j in range(m + 1):
                    if i or j:
                        a = a - out[k - i, m - j] * (math.comb(k, i) * math.comb(m, j) * whole[i, j][-1])
            out[k, m] = a / whole[0, 0][-1]
        return out

    def point(self, u, v):
        return self.rates(u, v, 0)[0, 0]

    def place(self, p):
        """The parameters of the point of the surface nearest to `p`."""
        if self.seeds is None:
            self.seeds = [(u, v, self.point(u, v)) for u in grid(self.ku, 10) for v in grid(self.kv, 10)]
        u, v, _ = min(self.seeds, key=lambda seed: math.dist(seed[2], p))
        ends = [(self.ku[0], self.ku[-1]), (self.kv[0], self.kv[-1])]

        def within(w, k):
            a, b = ends[k]
            return min(b, max(a, a + (w - a) % (b - a) if self.closed[k] else w))

        for _ in range(60):
            r = self.rates(u, v, 2)
            d = r[0, 0] - p
            su, sv = r[1, 0], r[0, 1]
            g, h = dot(d, su), dot(d, sv)
            a, b, c = dot(su, su) + dot(d, r[2, 0]), dot(su, sv) + dot(d, r[1, 1]), dot(sv, sv) + dot(d, r[0, 2])
            if a <= 0 or a * c - b * b <= 0:
                a, b, c = dot(su, su), dot(su, sv), dot(sv, sv)
            det = a * c - b * b
            if det <= 1e-14 * max(a, c) ** 2:   # a pole of the surface: one direction is no direction
                break
            du, dv = (c * g - b * h) / det, (a * h - b * g) / det
            here = dot(d, d)
            for _ in range(30):   # no farther than before
                nu, nv = within(u - du, 0), within(v - dv, 1)
                e = self.point(nu, nv) - p
                if dot(e, e) <= here * (1 + 1e-12) + 1e-24:
                    break
                du, dv = du / 2, dv / 2
            still = abs(nu - u) + abs(nv - v)
            u, v = nu, nv
            if still < 1e-15 * (ends[0][1] - ends[0][0]):
                break
        return u, v


# ---- what the formulas call

def curve(c, t):
    return c.point(t)


def patch(s, u, v):
    return s.point(u, v)


def nearest(shape, p):
    """The point of a curve or a surface nearest to `p`."""
    return shape.point(shape.place(p)) if isinstance(shape, Curve) else shape.point(*shape.place(p))


def tangent(c, p):
    """The unit tangent of a curve at `p`, the way it runs."""
    return unit(c.rates(c.place(p), 1)[1])


def curvature(c, p):
    """The curvature of a curve at `p`: in the plane positive where it turns left, in space never less
    than zero."""
    _, d, e = c.rates(c.place(p), 2)
    k = cross(d, e)
    return (k if len(d) == 2 else length(k)) / length(d) ** 3


def quickening(c, p):
    """How fast the curvature of a curve in the plane changes along it at `p`."""
    _, d, e, f = c.rates(c.place(p), 3)
    return cross(d, f) / length(d) ** 4 - 3 * cross(d, e) * dot(d, e) / length(d) ** 6


def binormal(c, p):
    """The direction square to the plane a curve in space keeps nearest to at `p`."""
    _, d, e = c.rates(c.place(p), 2)
    return unit(cross(d, e))


def span(c, p, q):
    """The length along a curve from `p` to `q`, less than zero where `q` comes first."""
    a, b = c.place(p), c.place(q)
    stops = [min(a, b), *(k for k in c.breaks if min(a, b) < k < max(a, b)), max(a, b)]
    total = 0.0
    for lo, hi in zip(stops, stops[1:]):
        parts = 8
        for i in range(parts):
            m, h = lo + (hi - lo) * (i + 0.5) / parts, (hi - lo) / parts / 2
            total += h * sum(w * length(c.rates(m + h * x, 1)[1]) for x, w in GAUSS)
    return total if a <= b else -total


# the points and weights of Gauss and Legendre, ten to an interval
GAUSS = [(s * x, w) for x, w in (
    (0.14887433898163122, 0.29552422471475287), (0.4333953941292472, 0.26926671930999635),
    (0.6794095682990244, 0.21908636251598204), (0.8650633666889845, 0.1494513491505806),
    (0.9739065285171717, 0.06667134430868814)) for s in (1, -1)]


def normal(s, p):
    """The unit normal of a surface at `p`: its u direction crossed with its v direction."""
    r = s.rates(*s.place(p), 1)
    return unit(cross(r[1, 0], r[0, 1]))


def curvatures(s, p):
    """The two principal curvatures of a surface at `p`, the greater first, positive where it curves
    toward its normal."""
    r = s.rates(*s.place(p), 2)
    n = unit(cross(r[1, 0], r[0, 1]))
    e, f, g = dot(r[1, 0], r[1, 0]), dot(r[1, 0], r[0, 1]), dot(r[0, 1], r[0, 1])
    a, b, c = dot(r[2, 0], n), dot(r[1, 1], n), dot(r[0, 2], n)
    det = e * g - f * f
    mean, gauss = (e * c - 2 * f * b + g * a) / (2 * det), (a * c - b * b) / det
    apart = math.sqrt(max(0.0, mean * mean - gauss))
    return Vec((mean + apart, mean - apart))


def made(table, scope, evaluate):
    """The curve or the surface a case's table says, its poles evaluated in `scope`."""
    def pole(p):
        return evaluate(p, scope)
    if "degree" in table:
        poles = [pole(p) for p in table["poles"]]
        n = len(poles)
        return Curve(table["degree"], table.get("knots") or clamped(table["degree"], n), poles,
                     table.get("weights") or [1.0] * n)
    poles = [[pole(p) for p in row] for row in table["poles"]]
    counts = len(poles), len(poles[0])
    return Surface(table["degrees"],
                   table.get("knots") or [clamped(d, n) for d, n in zip(table["degrees"], counts)],
                   poles, table.get("weights") or [[1.0] * counts[1]] * counts[0])


FUNCTIONS = {"curve": curve, "patch": patch, "nearest": nearest, "tangent": tangent, "normal": normal,
             "binormal": binormal, "curvature": curvature, "curvatures": curvatures, "span": span,
             "quickening": quickening}
