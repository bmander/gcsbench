"""What the harness reads: the cases (cases/**/*.md), the solvers (solvers.json), and where a solver's
implementation of a case lives. Standard library only (tomllib: Python 3.11 or later)."""
import json
import os
import re
import tomllib
from itertools import groupby

import freeform
from formula import FUNCTIONS, Pose, Vec, evaluate, names_in, value

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CATEGORIES = {"plane": "Plane geometry", "space": "Geometry in space", "assembly": "Assemblies"}
TASKS = ("solve", "edit", "move", "drag", "diagnose")
# a condition within this of holding holds: a length over the case's size, or a pure number
HOLDS = 1e-6
# a configuration within this of the answer, over the case's size, is the answer
NEAR = 1e-3
# and where it is dragged: the pointer is a wish, which many solvers meet only nearly
NEAR_DRAGGED = 1e-2
# a condition that reads the first and none of the second is of directions alone
DIRECTIONS = r"\b(along|angle|tangent|normal|binormal|phase)\("
LENGTHS = r"\b(at|dist|off|nearest|span)\("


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
        self.shapes = {name: (table, {n for p in leaves(table["poles"]) for n in names_in(p)})
                       for name, table in meta.get("shapes", {}).items()}
        # the numbers of a part's shapes may be written as formulas too
        self.meta["parts"] = {name: [{kind: [evaluate(x, {}) for x in numbers] for kind, numbers in shape.items()}
                                     for shape in shapes] for name, shapes in meta.get("parts", {}).items()}
        self.start = self.answer(0.0, "start" if "start" in meta else "answer")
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
        for name in [*self.names, *meta_names(self.meta)]:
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
        if not hasattr(self, "still"):   # the shapes made of numbers alone, which never move
            self.still = {k: freeform.made(t, {}, evaluate) for k, (t, names) in self.shapes.items()
                          if not names}
        scope = {"s": s, **self.still}
        for name, formula in self.meta.get("let", {}).items():
            scope[name] = evaluate(formula, scope)
            self.shape(scope, {name})
        return scope

    def shape(self, scope, changed):
        """Make in `scope` the shapes with a pole among the `changed` names, once they are all there."""
        for name, (table, names) in self.shapes.items():
            if names & changed and names <= scope.keys():
                scope[name] = freeform.made(table, scope, evaluate)

    def sent(self, s):
        """The numbers a solver is sent at `s`."""
        scope = self.scope(s)
        return {k: scope[k] for k in self.sends}

    def answer(self, s, table="answer"):
        """Where the answer puts each thing it names, at `s`."""
        scope, out = self.scope(s), {}
        for name, formula in self.meta.get(table, {}).items():
            scope[name] = out[name] = evaluate(formula, scope)
            self.shape(scope, {name})
        return out

    def misses(self, values, s):
        """Each condition, with how far it is from holding: a length over the case's size, a curvature
        times it, its rate along the curve times its square, or a pure number where the condition is of directions alone."""
        scope = {**self.scope(s), **values}
        self.shape(scope, set(values))
        for text in self.holds:
            left, sign, right = re.split(r"(>?=)", text)
            miss = evaluate(left, scope) - evaluate(right, scope)
            miss = max(0.0, -miss) if sign == ">=" else abs(miss) if isinstance(miss, (int, float)) \
                else max(map(abs, miss))
            if "quickening(" in text:
                yield text, miss * self.size ** 2
            elif re.search(r"\bcurvatures?\(", text) and not re.search(LENGTHS, text):
                yield text, miss * self.size
            elif re.search(DIRECTIONS, text) and not re.search(LENGTHS, text):
                yield text, miss
            else:
                yield text, miss / self.size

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

    def read(self, at):
        """The things of a reply that the case names, as values."""
        return {k: value(at[k]) for k in self.names}

    def shapes_at(self, values, s):
        """The poles of every shape that moves, with everything standing at `values`."""
        moving = [name for name, (_, names) in self.shapes.items() if names]
        if not moving:
            return {}
        scope = {**self.scope(s), **values}

        def poles(table):
            rows = table["poles"] if "degrees" in table else [table["poles"]]
            out = [[list(evaluate(p, scope)) for p in row] for row in rows]
            return out if "degrees" in table else out[0]
        return {name: poles(self.shapes[name][0]) for name in moving}

    def corners(self, part):
        """Points of a part that together tell where it stands: its shapes' own corners."""
        out = []
        for shape in self.meta["parts"][part]:
            if "box" in shape:
                a, b = shape["box"][:3], shape["box"][3:]
                out += [(x, y, z) for x in (a[0], b[0]) for y in (a[1], b[1]) for z in (a[2], b[2])]
            elif "ball" in shape:
                out += [tuple(shape["ball"][:3])]
            elif "sheet" in shape:
                p = shape["sheet"]
                out += [(p[i], p[i + 1], 0) for i in range(0, len(p), 2)]
            else:   # a cylinder, a cone or a ring
                (numbers,) = shape.values()
                out += [tuple(numbers[:3]), tuple(numbers[3:6])]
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
    """The header with what its [repeat] table says written out. `[repeat]` gives letters and how many
    times each, `i = 20`; an entry with a letter in braces is then written once for each i from 0, the
    arithmetic in the braces worked out: `P{2*i+1}`. Neighboring entries of one letter are repeated
    together, so that each round can use the one before."""
    counts = meta.get("repeat", {})

    def texts(x):
        if isinstance(x, (dict, list)):
            return [t for v in (x.items() if isinstance(x, dict) else x) for t in texts(list(v) if isinstance(v, tuple) else v)]
        return [x] if isinstance(x, str) else []

    def letter(x):
        """The letter an entry is written out by, or None."""
        found = {n for text in texts(x) for braces in re.findall(r"\{(.*?)\}", text)
                 for n in names_in(braces)} & counts.keys()
        if len(found) > 1:
            raise ValueError(f"{x} is repeated by {' and '.join(sorted(found))}")
        return found.pop() if found else None

    def written(x, by, i):
        if isinstance(x, str):
            return re.sub(r"\{(.*?)\}", lambda m: str(int(evaluate(m[1], {by: i}))), x)
        if isinstance(x, list):
            return [written(v, by, i) for v in x]
        if isinstance(x, dict):
            return {written(k, by, i): written(v, by, i) for k, v in x.items()}
        return x

    def spread(entries):
        out = []
        for by, run in groupby(entries, key=letter):
            run = list(run)
            out += [written(e, by, i) for i in range(counts[by]) for e in run] if by else run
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


def leaves(nested):
    """The entries of lists in lists, as text."""
    return [x for v in nested for x in leaves(v)] if isinstance(nested, list) else [str(nested)]


def meta_names(meta):
    return [*meta.get("let", {}), *meta.get("shapes", {})]


def length_of(v):
    return sum(a * a for a in v) ** 0.5


def read_case(path):
    with open(path, encoding="utf-8") as f:
        text = f.read()
    _, header, body = text.split("+++\n", 2)
    cid = os.path.relpath(path, os.path.join(ROOT, "cases"))[:-3].replace(os.sep, "/")
    return Case(cid, tomllib.loads(header), body.strip())


def listed():
    """The id of every case there is, by file."""
    return [f"{category}/{f[:-3]}" for category in CATEGORIES
            for f in sorted(os.listdir(os.path.join(ROOT, "cases", category))) if f.endswith(".md")]


def cases(asked=()):
    """The cases asked for by id or by category, or every one, category by category in the board's
    order. Reading a case checks it, which takes a moment."""
    wanted = [cid for cid in listed() if not asked or cid in asked or cid.split("/")[0] in asked]
    out = []
    for category in CATEGORIES:
        found = [read_case(os.path.join(ROOT, "cases", f"{cid}.md")) for cid in wanted
                 if cid.split("/")[0] == category]
        out += sorted(found, key=lambda c: (TASKS.index(c.task), c.id))
    return out


def solvers():
    with open(os.path.join(ROOT, "solvers.json"), encoding="utf-8") as f:
        return json.load(f)["solvers"]


def flags(solver, name):
    """What a solver's refuses.toml, workarounds.toml or elegance.toml says, by case id."""
    path = os.path.join(ROOT, "solvers", solver["name"], f"{name}.toml")
    if not os.path.exists(path):
        return {}
    with open(path, "rb") as f:
        return tomllib.load(f)


def refusal(solver, case):
    """Why a solver has no way to state a case, or None where it has one."""
    return solver.get("refuses", {}).get(case.category) or flags(solver, "refuses").get(case.id)


def source(solver, case):
    """The path of a solver's implementation of a case, from the repository's root."""
    return solver["source"].format(case=case.id, category=case.category, name=case.name,
                                   name_snake=case.name.replace("-", "_"))
