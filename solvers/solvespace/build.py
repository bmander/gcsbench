#!/usr/bin/env python3
"""Build the gcsbench runner for SolveSpace: its solver library, libslvs, from SolveSpace's source at
COMMIT, checked out into solvers/solvespace/upstream/, and run.cpp with every case linked to it. Needs
git, CMake and a C++17 compiler. Standard library only."""
import glob
import os
import subprocess

HERE = os.path.dirname(os.path.abspath(__file__))
UPSTREAM = os.path.join(HERE, "upstream")
REPOSITORY = "https://github.com/solvespace/solvespace"
COMMIT = "49855409ee15562030563eeda2ce6c06cc6e5f4a"


def run(*command, **more):
    subprocess.run(command, check=True, **more)


def main():
    git = ("git", "-C", UPSTREAM)
    if not os.path.isdir(os.path.join(UPSTREAM, ".git")):
        os.makedirs(UPSTREAM, exist_ok=True)
        run(*git, "init", "-q")
    have = subprocess.run([*git, "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()
    if have != COMMIT:
        run(*git, "fetch", "-q", "--depth", "1", REPOSITORY, COMMIT)
        run(*git, "checkout", "-q", "--detach", COMMIT)
    run(*git, "submodule", "update", "-q", "--init", "--depth", "1", "extlib/eigen", "extlib/mimalloc")
    made = os.path.join(HERE, "build")
    run("cmake", "-S", UPSTREAM, "-B", made, "-DCMAKE_BUILD_TYPE=Release", "-DENABLE_GUI=OFF",
        "-DENABLE_CLI=OFF", "-DENABLE_TESTS=OFF", "-DENABLE_OPENMP=OFF", stdout=subprocess.DEVNULL)
    run("cmake", "--build", made, "--target", "slvs", "-j", str(os.cpu_count()),
        stdout=subprocess.DEVNULL)
    os.makedirs(os.path.join(HERE, "bin"), exist_ok=True)
    library = os.path.join(made, "bin")
    run(os.environ.get("CXX", "c++"), "-std=c++17", "-O2", "-Wall", "-o",
        os.path.join(HERE, "bin", "run"), os.path.join(HERE, "run.cpp"),
        *sorted(glob.glob(os.path.join(HERE, "cases", "*", "*.cpp"))),
        "-I", os.path.join(UPSTREAM, "include"), "-I", HERE, f'-DCOMMIT="{COMMIT[:12]}"',
        "-L", library, "-lslvs", f"-Wl,-rpath,{library}")


if __name__ == "__main__":
    main()
