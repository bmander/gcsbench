"""What the harness reads: the cases (cases/**/*.md), the solvers (solvers.json), and where a solver's
implementation of a case lives. Standard library only (tomllib: Python 3.11 or later)."""
import json
import os
import re
import tomllib
from itertools import groupby

from formula import FUNCTIONS, Pose, Vec, evaluate

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CATEGORIES = {"plane": "Plane geometry", "space": "Geometry in space", "assembly": "Assemblies"}
TASKS = ("solve", "edit", "move", "drag", "diagnose")
# a condition within this of holding holds: a length over the case's size, or a pure number
HOLDS = 1e-6
# a configuration within this of the answer, over the case's size, is the answer
NEAR = 1e-3
# and where it is dragged: the pointer is a wish, which many solvers meet only nearly
NEAR_DRAGGED = 1e-2


class Case:
    """One case: its header (`meta`), its description, and what they say of each frame."""

    def __init__(self, cid, meta, text):
        self.id, self.meta, self.text = cid, repeated(meta), text
        meta = self.meta
        self.category, self.name = cid.split("/")
        self.title, self.task = meta["title"], meta["task"]
        self.size = float(meta["size"])
        self.frames = meta.get("frames", 1)
        self.holds = meta.get("holds", [])
        self.diagnosis = meta.get("diagnosis")
        self.sends = meta.get("sends", [])
        self.pointer = meta.get("drag")
        self.near = NEAR_DRAGGED if self.pointer else NEAR
        self.start = {k: evaluate(v, {}) for k, v in meta["start"].items()} \
            if "start" in meta else self.answer(0.0)
        self.names = list(self.start)
        self.check()

    def check(self):
        """Stop on a header that cannot be graded as it is written."""
        def bad(why):
            raise ValueError(f"{self.id}: {why}")
        if self.category not in CATEGORIES:
            bad(f"no category {self.category}")
        if self.task not in TASKS:
            bad(f"no task {self.task}")
        if (self.task == "diagnose") != bool(self.diagnosis):
            bad("a case has a [diagnosis] where its task is diagnose, and only there")
        if (self.task == "drag") != bool(self.pointer):
            bad("a case names what is dragged (drag) where its task is drag, and only there")
        if self.task in ("solve", "diagnose") and (self.sends or self.frames != 1):
            bad("a solve has one frame and is sent no numbers")
        if self.task == "drag" and self.pulled() not in self.names:
            bad(f"drags {self.pulled()}, which it does not name")
        for name in self.names:
            if name in FUNCTIONS or name == "pi":
                bad(f"{name} is a function's name")
        if self.task == "diagnose":
            return
        if set(self.meta["answer"]) - set(self.names):
            bad("an answer names what the start does not")
        # the answer must satisfy the conditions itself, at every frame of the finest run
        for k in range(1, 4 * self.frames + 1):
            s = k / (4 * self.frames)
            whole = {**self.start, **self.answer(s)}
            for text, miss in self.misses(whole, s):
                if miss > HOLDS * 1e-3:
                    bad(f"its own answer misses {text!r} by {miss:.1e} at s = {s:g}")

    def pulled(self):
        """The thing the pointer pulls: a point, or the part a point of which is pulled."""
        return self.pointer if isinstance(self.pointer, str) else self.pointer[0]

    def scope(self, s):
        """The names a formula may read at `s`, from 0 at the start to 1 at the last frame."""
        scope = {"s": s}
        for name, formula in self.meta.get("let", {}).items():
            scope[name] = evaluate(formula, scope)
        return scope

    def sent(self, s):
        """The numbers a solver is sent at `s`."""
        scope = self.scope(s)
        return {k: scope[k] for k in self.sends}

    def answer(self, s):
        """Where the answer puts each thing it names, at `s`."""
        scope, out = self.scope(s), {}
        for name, formula in self.meta.get("answer", {}).items():
            out[name] = evaluate(formula, {**scope, **out})
        return out

    def misses(self, values, s):
        """Each condition, with how far it is from holding: a length over the case's size, or a pure
        number where the condition is of directions alone."""
        scope = {**self.scope(s), **values}
        for text in self.holds:
            left, right = text.split("=")
            miss = evaluate(left, scope) - evaluate(right, scope)
            miss = abs(miss) if isinstance(miss, float) else max(map(abs, miss))
            pure = re.search(r"\b(along|angle)\(", text) and not re.search(r"\b(at|dist|off)\(", text)
            yield text, miss if pure else miss / self.size

    def stray(self, values, s):
        """How far `values` stands from the answer, over the case's size: the farthest any named thing
        is from where it should be, and which."""
        worst, which = 0.0, None
        for name, want in self.answer(s).items():
            got = values[name]
            if isinstance(want, Pose):
                far = max(length_of(got.at(p) - want.at(p)) for p in self.corners(name))
            elif isinstance(want, Vec):
                far = length_of(got - want)
            else:
                far = abs(got - want)
            if far / self.size > worst:
                worst, which = far / self.size, name
        return worst, which

    def corners(self, part):
        """Points of a part that together tell where it stands: its shapes' own corners."""
        out = []
        for shape in self.meta["parts"][part]:
            if "box" in shape:
                a, b = shape["box"][:3], shape["box"][3:]
                out += [(x, y, z) for x in (a[0], b[0]) for y in (a[1], b[1]) for z in (a[2], b[2])]
            else:
                out += [tuple(shape["cylinder"][:3]), tuple(shape["cylinder"][3:6])]
        # a cylinder alone would not see its own spin
        r = max(max(map(abs, p)) for p in out)
        return out + [(r, 0, 0), (0, r, 0), (0, 0, r)]

    def ladder(self):
        """How many frames the motion is run in beside its own number, fewest first."""
        if self.task in ("solve", "diagnose"):
            return []
        if self.task == "edit":
            return [1, 2, 4, 8, 16]
        return sorted({max(2, self.frames // 4), self.frames // 2, self.frames,
                       2 * self.frames, 4 * self.frames})


def repeated(meta):
    """The header with what its [repeat] table says written out. `[repeat]` gives a letter and how many
    times, `i = 20`; an entry with braces in it is then written once for each i from 0, the arithmetic
    in the braces worked out: `P{2*i+1}`. Neighboring entries with braces are repeated together, so
    that each round can use the one before."""
    (letter, count), = meta.get("repeat", {"i": 0}).items()

    def written(x, i):
        if isinstance(x, str):
            return re.sub(r"\{(.*?)\}", lambda m: str(int(evaluate(m[1], {letter: i}))), x)
        if isinstance(x, list):
            return [written(v, i) for v in x]
        if isinstance(x, dict):
            return {written(k, i): written(v, i) for k, v in x.items()}
        return x

    def spread(entries):
        entries = list(entries)
        out = []
        for braced, run in groupby(entries, key=lambda e: written(e, 0) != e):
            run = list(run)
            out += [written(e, i) for i in range(count) for e in run] if braced else run
        return out

    out = {}
    for key, table in meta.items():
        keyed = isinstance(table, dict)
        if key == "draw":
            keyed = False
            out[key] = {k: spread(v) for k, v in table.items()}
        elif keyed and key != "repeat":
            out[key] = dict(map(tuple, spread([[k, v] for k, v in table.items()])))
        elif key == "holds":
            out[key] = spread(table)
        else:
            out[key] = table
    return out


def length_of(v):
    return sum(a * a for a in v) ** 0.5


def read_case(path):
    with open(path, encoding="utf-8") as f:
        text = f.read()
    _, header, body = text.split("+++\n", 2)
    cid = os.path.relpath(path, os.path.join(ROOT, "cases"))[:-3].replace(os.sep, "/")
    return Case(cid, tomllib.loads(header), body.strip())


def cases():
    """Every case, category by category in the board's order."""
    out = []
    for category in CATEGORIES:
        folder = os.path.join(ROOT, "cases", category)
        found = [read_case(os.path.join(folder, f)) for f in sorted(os.listdir(folder))
                 if f.endswith(".md")]
        out += sorted(found, key=lambda c: (TASKS.index(c.task), c.id))
    return out


def solvers():
    with open(os.path.join(ROOT, "solvers.json"), encoding="utf-8") as f:
        return json.load(f)["solvers"]


def source(solver, case):
    """The path of a solver's implementation of a case, from the repository's root."""
    return solver["source"].format(case=case.id, category=case.category, name=case.name,
                                   name_snake=case.name.replace("-", "_"))
