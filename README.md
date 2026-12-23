# gcsbench

**The board: [bmander.github.io/gcsbench](https://bmander.github.io/gcsbench/).**

A benchmark for geometric constraint solvers: the part of a CAD system that makes a sketch or an
assembly hold what was said of it, and keeps it so while a dimension changes or a part is dragged. It is
the sister of [brep-bench](https://github.com/bmander/brep-bench), and works as it does.

It asks what a dream solver would do, not only what solvers do now: a case nobody passes is a target.
[docs/dream.md](docs/dream.md) is the list, drawn first from what the makers of commercial solvers say
theirs can do, and then going past it.

A case is a figure in words with a closed-form answer. Each solver has one implementation of each case,
written the way that solver is meant to be used. There are three categories:

- **plane geometry**: sketches and linkages, of lines, circles, ellipses and splines;
- **geometry in space**, without solids: points, lines, planes, curves and freeform surfaces;
- **assemblies**: rigid parts and the joints between them.

Some cases are solved once. Others are motions: a number is driven, or a point is dragged by a
pointer, and the solver is graded at every frame. It passes if every condition holds and the figure is
the one that continues from the frame before. One that holds every condition in some other
configuration has **jumped**, an outcome of its own.

[SPEC.md](SPEC.md) has the rules, and [docs/solvers.md](docs/solvers.md) which solvers are here. There
are 116 cases and seven solvers so far.

## Running it

Python 3.11 or later runs the harness, with nothing to install. The solvers need Node, Rust, CMake with a
C++ compiler, and Python's `venv`; each is built on its own.

```bash
python3 harness/build.py                 # every solver, or name some
```

```bash
python3 harness/run.py                   # every solver on every case, into results/
```

```bash
python3 harness/run.py --solver ezpz plane/four-bar
```

```bash
python3 harness/site.py && python3 -m http.server -d site
```

A push to the default branch publishes the board, rendered from the results committed with it
([site.yml](.github/workflows/site.yml)). It runs no solver, so commit `results/` after a run.

The site's case pages play each solver's answer over the true one, frame by frame. They load three.js and
KaTeX from a CDN.

## Adding a case or a solver

A case is one file in `cases/<category>/`. A solver is an entry in `solvers.json` and a program that
speaks the protocol in SPEC.md: one JSON object a line, a frame in and a frame out. An implementation that
has to go round something its solver lacks says so in the solver's `workarounds.toml`, and a case the
solver has no way to state is in its `refuses.toml`, with the reason.

## License

MIT or Apache-2.0, as you choose. Each solver is under its own license, fetched when it is built and not
kept here; the program built in `solvers/solvespace` links SolveSpace's library, which is GPL-3.0-or-later.
