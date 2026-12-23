# gcsbench specification, version 0.4

gcsbench compares geometric constraint solvers, and is built like
[brep-bench](https://github.com/bmander/brep-bench). Each **case** describes a figure in plain words:
what is given, what must hold, and, for some, how it is moved. Each **solver** has its own
**implementation** of each case, written the way that solver's users write. A **runner** puts the
case to the solver and reports where everything stands. The **harness** grades every answer the same
way.

## Principles

- **No canonical script.** A case is a description, not code. There is no common sketch format for
  solvers to import, and no implementation is privileged.
- **Neutral answers.** Every answer is a closed form, worked out in the case and checked by the
  harness against the case's own conditions at four times as many frames as are graded. None comes
  from a solver.
- **Where a figure lands matters.** Constraints usually have several solutions, and a solver that
  hops between them is no use to someone dragging a sketch. So a case grades the configuration as
  well as the conditions, and names in its answer only what is clear.
- **A solver never sees what comes next.** A motion is sent one frame at a time.
- **A refusal ranks above a wrong answer.** A solver that says "I cannot" is more useful than one
  that reports success and is wrong. A case with no implementation yet is *missing*, which is neither.
- **A case nobody passes is a target.** Cases come from [the list of what a dream solver can
  do](docs/dream.md), not from what the solvers here can.
- **The same rules for every solver.** They change only by a versioned edit to this file.

## Categories and tasks

A case is in one of three categories, by what it is made of:

| category | made of |
|---|---|
| `plane` | points, lines, circles, ellipses and NURBS curves in a plane |
| `space` | points, lines, planes, NURBS curves and surfaces, and simple surfaces such as a sphere, in space, with no solid bodies |
| `assembly` | rigid parts, each a frame, held together by mates and joints |

and asks one of five things:

| task | asks | frames |
|---|---|---|
| `solve` | the figure that meets the conditions, from a rough start | 1 |
| `edit` | the same figure after a dimension is changed, in one step | 1 |
| `move` | where everything stands as a driven number runs its course | many |
| `drag` | where everything stands as a pointer pulls one point | many |
| `diagnose` | how many freedoms are left, whether anything is said twice, whether anything conflicts, or how many solutions there are | 1 |

## A case

A case is a Markdown file, `cases/<category>/<name>.md`; its id is the path without the extension.
A TOML header between `+++` lines holds what is graded, and the text after it describes the figure.
The text says everything an implementer needs: the header is the harness's.

| key | |
|---|---|
| `title`, `task`, `tags` | |
| `size` | a length about as large as the figure, which distances are measured against |
| `frames` | how many frames a motion has (1 if unsaid) |
| `sends` | the numbers a solver is sent each frame |
| `drag` | what the pointer pulls, in a `drag`: a point, or a part and a point of it, `["head", 6, 0, -2]` |
| `exact`, `tex` | where the answer comes from, in words and in LaTeX |
| `holds` | the conditions, each `left = right`, or `left >= right` for a limit |
| `[repeat]` | `i = 20`: every entry with braces is written out for `i` from 0 to 19, `P{2*i+1}` worked out; neighbors with the same letter in braces go round together |
| `[start]` | where everything stands before the first frame, by formulas as in `[answer]`; the answer at `s = 0` if unsaid |
| `[let]` | names for the formulas below, worked out in order |
| `[answer]` | where each thing stands |
| `[diagnosis]` | `freedoms`, `redundant`, `conflict`, `solutions`: those of them that are graded. `conflict` is true wherever the conditions cannot all hold, though no count of them shows it |
| `[shapes]` | NURBS curves and surfaces, one table each: below |
| `[parts]` | the shapes a part is drawn as: `box = [x0, y0, z0, x1, y1, z1]`, `cylinder = [ax, ay, az, bx, by, bz, r]`, or `sheet = [x0, y0, x1, y1, x2, y2, x3, y3]`, a flat facet, in its own frame |
| `[draw]` | what the page draws besides: `lines` between things the case names, or places written out, which may use a number that is sent; `circles`, `balls`, `trace`, `floor`, `water`, the surface in a box of three sizes that stands on its own origin, at a height the case names, and `still`, a list of the `cylinder`, `cone` and `ring` that do not move. The radius of a circle or a ball is a number, or the name of one, or of a point it goes through. `about` is the place the page draws from, for a figure far from the origin |

Coordinates are right-handed, with z up in space. Lengths have no unit. Angles in text are in degrees
where marked and otherwise in radians; every angle sent is in radians.

A thing is a list of numbers: one is a **number** (a radius), two a **point in the plane**, three a
**point in space**, and seven a **part**: where its origin stands, and the unit quaternion
(w, x, y, z) that turns it. A quaternion and its negative are the same.

### Curves and surfaces

`[shapes.NAME]` is a NURBS curve, with a `degree` and a list of `poles`, or a surface, with `degrees`
and rows of poles, `poles[i][j]`. `weights` are all 1 if unsaid, and `knots`, written out with their
repeats, are clamped and evenly spaced. A pole is numbers, or a formula of the things the case
names, so a curve may be what is to be found. `on = "part"` puts the poles in that part's frame, and
`hidden = true` keeps the shape off the page. `pipe = r` draws a curve as a pipe of that radius.

The case's text gives the same numbers, so that an implementer needs nothing from the header.

### Formulas

A formula (`harness/formula.py`) reads `s`, which runs from 0 at the start to 1 at the last frame, the
names in `[let]`, and the things the case names. It has the arithmetic of Python, `[x, y]` and
`[x, y, z]` for vectors, and:

| | |
|---|---|
| `dist(P, Q)`, `off(P, A, B)` | between two points; from a point to the line `AB` |
| `apex(A, B, a, b)` | the point `a` from `A` and `b` from `B`, on the left of `AB` |
| `angle(U, V)` | from the direction `U` to `V`: signed in the plane, from 0 to π in space |
| `dot`, `cross`, `unit`, `len`, `x`, `y`, `z` | of vectors |
| `frame(O, X, Y)` | the part whose origin is `O` and whose x and y axes run along `X` and `Y` |
| `at(part, x, y, z)`, `along(part, x, y, z)` | a point, and a direction, of a part |
| `summit(A, B, C, a, b, c)` | the point `a`, `b` and `c` from three points in space, on the side from which they run anticlockwise |
| `meet(A, B, C, D)` | where the lines $AB$ and $CD$ of the plane cross |
| `turn(V, axis, a)` | a vector turned about an axis |
| `into(part, P)` | a point in space, as the part's frame has it |
| `spin(part)` | the angle a part is turned through about the z axis, from the x axis |
| `phase(a)` | an angle, less its whole turns: 0 where two gears are in mesh |
| `pick(u, a, b)` | `a` where `u` is 0 or more, otherwise `b`: for a motion that goes through stages |
| `turn90(V)` | a direction in the plane, turned a quarter anticlockwise |
| `curve(C, t)`, `patch(S, u, v)` | the point of a curve or a surface at its parameters |
| `nearest(shape, P)` | the point of a curve or a surface nearest to `P` |
| `tangent(C, P)`, `binormal(C, P)`, `normal(S, P)` | unit directions, where the shape is nearest to `P` |
| `curvature(C, P)`, `curvatures(S, P)` | there: a curve's, positive in the plane where it bends to the left; a surface's two principal ones |
| `quickening(C, P)` | how fast the curvature of a curve in the plane changes along it there |
| `span(C, P, Q)` | the length along a curve from where it is nearest to `P` to where it is nearest to `Q` |
| `rad`, `deg`, `sqrt`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `hypot`, `abs`, `min`, `max`, `pi` | |

### When an answer is clear

A case is graded on its configuration only where a careful reader would agree on it:

- a `solve` or an `edit` gives a start near one solution and says in words which it is;
- a `move` starts on a solution and never passes through a place where two branches meet, so there is
  one motion that continues it;
- a `drag` keeps the pointer within reach of the point it pulls, so the point can be at the pointer,
  and the rest of the figure is then settled by the conditions and by continuity. Where several
  things could give way to the pointer, the answer names only what does not depend on which.

A drag that takes the pointer out of reach is not graded on where the point stops: solvers differ, and
none is wrong. The exception is a limit the case states, `>=`, that leaves one plain nearest place: there
the figure waits at the limit until the pointer comes back.

## An implementation

One file for each case, named for it, in the solver's own language or API. It states every condition
the case does, in the forms the solver has for them. An implementer may try several statements and
keep the one the solver takes best; that is what a user would do. It may not work the answer out:
no numbers solved by hand, no start better than the one it is given, and no stepping between
frames in its own code. A solver's own continuation, if it has one, is its own to use.

A solver's settings, such as its limit on iterations, are its implementer's to choose, once for all the
cases: they are set in the runner, not in an implementation.

- **Workarounds** are marked †, with the reason, in the solver's `workarounds.toml`: a condition
  replaced by a construction, a rigid part made of something else, a pointer turned into a constraint.
- **Elegance** is marked ✦ in `elegance.toml`, for an implementation that shows a solver at its best.

Both are read by people and neither changes the grade.

A solver that has no way to state a case is *refused*, with the reason in its `refuses.toml`. A whole
category may be refused in `solvers.json`.

## A runner

`solvers.json` lists the solvers. `build` makes a solver's runner ready, `command` runs it, and
`source` is where its implementation of a case is.

    <command> --version        prints the solver's name and version, on one line
    <command> <case id>        answers one case, over standard input and output

Messages are JSON, one object to a line. Lines from the runner that are not JSON objects with a
`status` are ignored, so a solver may print what it likes.

1. The runner loads, and says `{"status": "ready"}`, or `{"status": "refused", "reason": "…"}` and
   ends. Loading is not timed.
2. The harness sends `{"start": {"A": [0, 0], …}}`.
3. For each frame the harness sends `{"frame": k, "numbers": {"t": 0.17}}`. The numbers are the case's
   `sends`, and are empty for a `solve` or a `diagnose`.
4. The runner answers with one line:
   - `{"status": "ok", "at": {"A": [0, 0], …}, "seconds": 0.0004}`, with everything the start named;
   - for a `diagnose`, `{"status": "ok", "freedoms": 1, "redundant": false, "conflict": false}`, with
     `"solutions": 8` where it finds them all, and leaving out what the solver does not say;
   - `{"status": "unsolved", "reason": "…"}` where the solver itself reports that it found no answer.
     The next frame is still sent;
   - `{"status": "refused", "reason": "…"}`.
5. At the end of input the runner ends.

`seconds` is the time in the solver and in stating the case to it, without the reading and writing
of messages. The harness times each frame itself too, and keeps the smaller.

An answer is `ok` only if the solver says so. A runner does not check it.

## Grading

Each frame is graded, and a case has the outcome of its worst frame. Best first:

| outcome | |
|---|---|
| `pass` | the conditions hold, and the configuration is the answer |
| `refused` | the solver, or its binding, has no way to state the case |
| `unsolved` | the solver says it found no solution, and there is one, or cannot say that there is none |
| `jumped` | the conditions hold, and the configuration is another one |
| `wrong` | the solver says it is solved, and a condition does not hold; or a diagnosis is wrong |
| `crashed` | the runner ended, or answered nonsense |
| `timeout` | nothing for 10 seconds on a frame, or 60 to load |
| `missing` | not implemented yet |

- **A condition holds** where its two sides agree to `1e-6`, a length being taken over the case's
  `size`. Conditions on directions alone are pure numbers, and are not scaled. A curvature is one over a
  length, and is multiplied by the `size`, and how fast it changes by the `size` twice. A limit holds where it is missed by no more than that.
- **A configuration is the answer** where everything it names is within `1e-3` of the case's `size`
  of where the answer puts it: a pixel on a screen a thousand wide. For a part it is the farthest
  corner that counts. In a `drag` it is `1e-2`, because a pointer is a wish: many solvers meet it by
  least squares and stop a little short, which a hand on a mouse does not notice. Another
  configuration is far outside either.
- **In a drag**, that the point is at the pointer is part of the answer, not a condition.
- **In a diagnosis**, only what the case's `[diagnosis]` states is graded. A wrong statement is `wrong`;
  a missing one is `refused`.

### The fewest frames

A motion is easier to follow in small steps, and how large a step a solver can take is worth
knowing. So a `move` or a `drag` is run again with a quarter, a half, twice and four times its frames,
and an `edit` in 1, 2, 4, 8 and 16 steps. The board gives the **fewest frames** from which every
number tried, upward, passes. It does not change the outcome, which is the case's own number's.

### Time and memory

Times are the median over a case's frames, on the machine named in the results. They are for scale:
a solver called through WebAssembly or Python is timed through it, and the page says which it is.

Memory is the most the runner held resident at once in the case's own run, the language it runs in
included. A solver's **binary** is the files `solvers.json` lists for it, as built. None of this is
graded.

## Results

`results/<solver>.json` holds, for every case, the outcome and its reason, and for every frame where
everything stood, the largest miss (`miss`), the distance from the answer (`stray`) and the time.
Beside them are the peak memory of each case (`peak_mb`) and the size of the solver's `binary`. The site
is made from these, the cases and the implementations alone.
