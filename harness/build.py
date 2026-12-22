"""Build the solvers' runners: every one, or those named.

    python3 harness/build.py [NAME ...]

Runs each solver's `build` command from solvers.json, from the repository's root."""
import subprocess
import sys

from suite import ROOT, solvers


def main():
    failed = []
    for solver in solvers():
        if not solver.get("build") or sys.argv[1:] and solver["name"] not in sys.argv[1:]:
            continue
        print(f"building {solver['name']}", flush=True)
        if subprocess.run(solver["build"], cwd=ROOT).returncode:
            failed.append(solver["name"])
    if failed:
        sys.exit(f"not built: {', '.join(failed)}")


if __name__ == "__main__":
    main()
