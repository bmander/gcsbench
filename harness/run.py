"""Run the solvers over the cases and grade what they answer: results/<solver>.json.

    python3 harness/run.py                       every solver, every case
    python3 harness/run.py --solver planegcs     one solver (repeat for more)
    python3 harness/run.py plane/four-bar        one case (or a category, `plane`)

A solver's runner is started once for each case it is run on, and is sent the case one frame at a
time (SPEC.md, "A runner"): it never sees a frame before it has answered the last. A motion is run
again at other numbers of frames, to find how few it needs. Results of cases not run are kept.
Standard library only."""
import argparse
import datetime
import glob
import json
import os
import platform
import selectors
import signal
import statistics
import subprocess
import sys
import time

from formula import numbers, value
from suite import HOLDS, ROOT, cases, refusal, solvers, source

# best first: the outcome of a motion is its worst frame's
OUTCOMES = ("pass", "refused", "unsolved", "jumped", "wrong", "crashed", "timeout", "missing")
LOADING = 60.0   # seconds a runner may take to start
FRAME = 10.0     # seconds it may take over one frame


class Gone(Exception):
    """The runner ended, or said nothing in time."""

    def __init__(self, outcome, why):
        super().__init__(why)
        self.outcome, self.why = outcome, why


class Session:
    """One runner, on one case."""

    def __init__(self, solver, case):
        self.errors = open(os.path.join(ROOT, ".sessions", f"{os.getpid()}.txt"), "w+b")
        self.process = subprocess.Popen([*solver["command"], case.id], cwd=ROOT, bufsize=0,
                                        stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                        stderr=self.errors, start_new_session=True)
        self.waiting = selectors.DefaultSelector()
        self.waiting.register(self.process.stdout, selectors.EVENT_READ)
        self.held = b""

    def tell(self, message):
        try:
            self.process.stdin.write(json.dumps(message).encode() + b"\n")
        except BrokenPipeError:
            raise self.ended() from None

    def hear(self, limit):
        """The runner's next line that is a JSON object: a solver may print what it likes between."""
        end = time.monotonic() + limit
        while True:
            while b"\n" in self.held:
                line, self.held = self.held.split(b"\n", 1)
                try:
                    said = json.loads(line)
                except ValueError:
                    continue
                if isinstance(said, dict) and "status" in said:
                    return said
            if not self.waiting.select(max(0, end - time.monotonic())):
                raise Gone("timeout", f"no answer in {limit:g} s")
            more = os.read(self.process.stdout.fileno(), 1 << 16)
            if not more:
                raise self.ended()
            self.held += more

    def ended(self):
        try:
            code = self.process.wait(5)
        except subprocess.TimeoutExpired:
            return Gone("crashed", "it closed its output and went on running")
        self.errors.seek(0)
        said = [x for x in self.errors.read().decode(errors="replace").splitlines() if x.strip()]
        how = signal.Signals(-code).name if code < 0 else f"exit {code}"
        return Gone("crashed", f"{how}: {said[-1].strip()[:300]}" if said else how)

    def peak(self):
        """The most memory the runner has held resident at once, in megabytes, or None where the
        system does not say (it is read from Linux's /proc)."""
        try:
            with open(f"/proc/{self.process.pid}/status", encoding="utf-8") as f:
                return next(int(x.split()[1]) * 1024 / 1e6 for x in f if x.startswith("VmHWM"))
        except (OSError, StopIteration):
            return None

    def close(self):
        """End the runner, and whatever it started."""
        try:
            self.process.stdin.close()
            self.process.wait(1)
        except (subprocess.TimeoutExpired, OSError):
            pass
        try:
            os.killpg(self.process.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        self.process.wait()
        self.process.stdout.close()
        self.waiting.close()
        self.errors.close()
        os.unlink(self.errors.name)


def judged(case, reply, s):
    """The grade of one answer: its outcome, why, how far its worst condition is from holding, how
    far it is from the answer, and what it answered."""
    if reply["status"] in ("refused", "unsolved"):
        return reply["status"], str(reply.get("reason", "no reason given"))[:300], None, None, None
    if reply["status"] != "ok":
        return "crashed", f"answered {reply['status']!r}", None, None, None
    if case.diagnosis:
        return diagnosed(case, reply)
    try:
        got = {name: value(reply["at"][name]) for name in case.names}
        kinds = [n for n in case.names if len(numbers(got[n])) != len(numbers(case.start[n]))]
        if kinds:
            raise ValueError(f"{kinds[0]} is not of its kind")
        condition, miss = max(case.misses(got, s), key=lambda m: m[1])
        stray, which = case.stray(got, s)
    except (KeyError, TypeError, ValueError, ZeroDivisionError) as e:
        return "wrong", f"an answer that cannot be read: {e!r}"[:300], None, None, None
    at = {k: [float(f"{v:.10g}") for v in numbers(got[k])] for k in case.names}
    if miss > HOLDS:
        return "wrong", f"said to be solved, and {condition} is off by {miss:.1e}", miss, stray, at
    if stray > case.near:
        return ("jumped", f"every condition holds, but {which} is {stray:.2g} of the case's size "
                "from the answer", miss, stray, at)
    return "pass", "", miss, stray, at


def diagnosed(case, reply):
    said = {k: reply.get(k) for k in case.diagnosis}
    silent = [k for k, v in said.items() if v is None]
    wrong = [f"{k}: said {said[k]}, is {want}" for k, want in case.diagnosis.items()
             if said[k] is not None and said[k] != want]
    if wrong:
        return "wrong", "; ".join(wrong).lower(), None, None, said
    if silent:
        return "refused", f"does not say: {', '.join(silent)}", None, None, said
    return "pass", "", None, None, said


def run_frames(solver, case, frames):
    """One session at `frames` frames: a row for each, or one row where none could be asked; and
    the runner's peak memory in megabytes."""
    session, rows, peak = Session(solver, case), [], None
    try:
        said = session.hear(LOADING)
        if said["status"] == "refused":
            return [{"outcome": "refused", "why": str(said.get("reason", ""))[:300]}], None
        session.tell({"start": {k: numbers(v) for k, v in case.start.items()}})
        for k in range(1, frames + 1):
            s = k / frames
            began = time.perf_counter()
            session.tell({"frame": k, "numbers": case.sent(s)})
            reply = session.hear(FRAME)
            wall = time.perf_counter() - began
            own = reply.get("seconds")
            outcome, why, miss, stray, at = judged(case, reply, s)
            row = {"outcome": outcome, "seconds": float(f"{own if own and own <= wall else wall:.3g}")}
            for key, v in (("why", why), ("miss", miss), ("stray", stray), ("at", at)):
                if v not in (None, ""):
                    row[key] = float(f"{v:.3g}") if isinstance(v, float) else v
            rows.append(row)
            if outcome == "refused":
                break
    except Gone as gone:
        rows.append({"outcome": gone.outcome, "why": gone.why})
    finally:
        peak = session.peak()
        session.close()
    return rows, peak


def worst(rows):
    return max((r["outcome"] for r in rows), key=OUTCOMES.index)


def run_case(solver, case):
    refuses = refusal(solver, case)
    if refuses:
        return {"outcome": "refused", "why": refuses, "frames": []}
    if not os.path.exists(os.path.join(ROOT, source(solver, case))):
        return {"outcome": "missing", "why": "no implementation yet", "frames": []}
    rows, peak = run_frames(solver, case, case.frames)
    outcome = worst(rows)
    first = next(k for k, r in enumerate(rows, 1) if r["outcome"] == outcome)
    row = {"outcome": outcome, "why": rows[first - 1].get("why", ""), "frames": rows}
    timed = [r["seconds"] for r in rows if "seconds" in r and r["outcome"] != "refused"]
    if timed:
        row["seconds"], row["slowest"] = float(f"{statistics.median(timed):.3g}"), max(timed)
        if peak:
            row["peak_mb"] = float(f"{peak:.3g}")
    if outcome != "pass" and case.frames > 1:
        row["first"] = first
        row["bad"] = sum(r["outcome"] != "pass" for r in rows)
    if case.ladder() and outcome != "refused":
        row["ladder"] = {str(n): outcome if n == case.frames else worst(run_frames(solver, case, n)[0])
                         for n in case.ladder()}
        row["fewest"] = fewest(row["ladder"])
    return row


def fewest(ladder):
    """The fewest frames from which every number tried upward passed."""
    least = None
    for n in sorted(map(int, ladder), reverse=True):
        if ladder[str(n)] != "pass":
            break
        least = n
    return least


def binary(solver):
    """The size on disk of the solver as it is run: the files solvers.json's `binary` names."""
    files = [f for pattern in solver.get("binary", []) for f in glob.glob(pattern, root_dir=ROOT)]
    return {"bytes": sum(os.path.getsize(os.path.join(ROOT, f)) for f in files), "files": len(files)}


def host():
    name = platform.processor() or platform.machine()
    try:
        with open("/proc/cpuinfo", encoding="utf-8") as f:
            name = next(x.split(":", 1)[1].strip() for x in f if x.startswith("model name"))
    except (OSError, StopIteration):
        pass
    return {"processor": name, "cores": os.cpu_count(), "system": platform.system()}


def main():
    ask = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ask.add_argument("cases", nargs="*", help="a case's id, or a category")
    ask.add_argument("--solver", action="append", help="a solver's name in solvers.json")
    said = ask.parse_args()
    known, listed = cases(), solvers()
    unknown = [n for n in said.solver or [] if n not in [s["name"] for s in listed]]
    unknown += [c for c in said.cases if not any(c in (k.id, k.category) for k in known)]
    if unknown:
        sys.exit(f"not known: {', '.join(unknown)}")
    chosen = [c for c in known if not said.cases or c.id in said.cases or c.category in said.cases]
    os.makedirs(os.path.join(ROOT, ".sessions"), exist_ok=True)
    os.makedirs(os.path.join(ROOT, "results"), exist_ok=True)
    for solver in listed:
        if not solver.get("command") or said.solver and solver["name"] not in said.solver:
            continue
        version = subprocess.run([*solver["command"], "--version"], cwd=ROOT, capture_output=True,
                                 text=True)
        if version.returncode:
            sys.exit(f"{solver['name']} does not start (harness/build.py {solver['name']}?):\n"
                     f"{version.stderr.strip()[-600:]}")
        path = os.path.join(ROOT, "results", f"{solver['name']}.json")
        kept = {}
        if os.path.exists(path):
            with open(path, encoding="utf-8") as f:
                kept = json.load(f)["cases"]
        print(f"\n{version.stdout.strip()}")
        for case in chosen:
            row = kept[case.id] = run_case(solver, case)
            least = f"  from {row['fewest'] or '—'} frames" if "ladder" in row else ""
            took = f"  {row['seconds'] * 1e3:.3g} ms" if "seconds" in row else ""
            print(f"  {row['outcome']:9} {case.id}{took}{least}"
                  + (f"  — {row['why']}" if row["why"] else ""), flush=True)
        with open(path, "w", encoding="utf-8") as f:
            json.dump({"solver": solver["name"], "version": version.stdout.strip(),
                       "date": datetime.date.today().isoformat(), "host": host(),
                       "binary": binary(solver),
                       "cases": {c.id: kept[c.id] for c in known if c.id in kept}}, f,
                      ensure_ascii=False, separators=(",", ":"))
            f.write("\n")


if __name__ == "__main__":
    main()
