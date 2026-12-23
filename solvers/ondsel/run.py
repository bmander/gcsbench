"""The gcsbench runner for OndselSolver, the solver of FreeCAD's assemblies, through pyondsel.

    solvers/ondsel/.venv/bin/python solvers/ondsel/run.py CASE     a session (SPEC.md)
    solvers/ondsel/.venv/bin/python solvers/ondsel/run.py --version

A case's module gives `mechanism(m, numbers)`, which adds the parts, joints and motions to a model whose
parts stand where the last frame left them. OndselSolver runs a mechanism over a stretch of time; a
frame is one such run, in which nothing changes, so the solver is never told what comes next."""
import importlib.util
import json
import os
import sys
import tempfile
import time
from importlib.metadata import version

from pyondsel.asmt_solver import AsmtSolver
from pyondsel.solve_raw import solve_asmt_raw

from mechanism import Mechanism

HERE = os.path.dirname(os.path.abspath(__file__))


def say(**message):
    print(json.dumps(message), flush=True)


def main():
    asked = sys.argv[1] if len(sys.argv) > 1 else ""
    if asked == "--version":
        return print(f"OndselSolver, pyondsel {version('pyondsel')}")
    path = os.path.join(HERE, "cases", f"{asked.replace('-', '_')}.py")
    if not os.path.exists(path):
        sys.exit(f"no implementation of {asked}")
    spec = importlib.util.spec_from_file_location("implementation", path)
    implementation = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(implementation)
    if hasattr(implementation, "REFUSES"):
        return say(status="refused", reason=implementation.REFUSES)
    say(status="ready")
    at = json.loads(sys.stdin.readline())["start"]
    for line in sys.stdin:
        numbers = json.loads(line)["numbers"]
        began = time.perf_counter()
        m = Mechanism(at)
        implementation.mechanism(m, numbers)
        try:
            found = AsmtSolver()._parse(solve_asmt_raw(m.asmt()))
        except (RuntimeError, ValueError) as e:
            say(status="unsolved", reason=str(e).strip()[:200] or type(e).__name__,
                seconds=time.perf_counter() - began)
            continue
        if not found.times:  # what it returns where it could not put the mechanism together
            say(status="unsolved", reason="the run holds no instant: not assembled",
                seconds=time.perf_counter() - began)
            continue
        m.stood(found)
        at = m.answer(at)
        say(status="ok", at=at, seconds=time.perf_counter() - began)


if __name__ == "__main__":
    # pyondsel passes a solve through a file whose name two sessions at once may share
    with tempfile.TemporaryDirectory() as own:
        os.environ["TMPDIR"] = own
        main()
