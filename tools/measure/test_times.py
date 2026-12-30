#!/usr/bin/env python3
"""How long the Rust tests take to build and to run, and which are the slowest (#328).
python3 tools/measure/test_times.py <folder with the Cargo.toml> <target folder> <out.json> [cargo arguments, as CI has them]

First `cargo test --no-run` into the target folder (the build; cold when the folder is new), then each test program three
times, with the time of each test as the test harness tells it (`--report-time`, which a stable toolchain gives only with
RUSTC_BOOTSTRAP=1 in the environment of the test). The middle one of the three counts. The seconds of processor are given
too: on a busy computer they are the ones to compare. Original code."""

import json
import os
import pathlib
import resource
import statistics
import subprocess
import sys
import time

TOOLCHAIN = "+1.99.1"  # the one of ci.yml


def spent():
    """Seconds of processor that the programs started here have used so far: it hardly changes when the computer is busy."""
    used = resource.getrusage(resource.RUSAGE_CHILDREN)
    return used.ru_utime + used.ru_stime


def build(folder, target, more):
    start = time.monotonic()
    done = subprocess.run(["cargo", TOOLCHAIN, "test", "--locked", "--no-run", "--message-format=json", *more],
                          cwd=folder, env=dict(os.environ, CARGO_TARGET_DIR=str(target)), capture_output=True, text=True)
    took = time.monotonic() - start
    if done.returncode:
        sys.exit(done.stderr[-3000:])
    programs = []
    for line in done.stdout.splitlines():
        m = json.loads(line) if line.startswith("{") else {}
        if m.get("profile", {}).get("test") and m.get("executable"):
            programs.append((m["target"]["name"], m["executable"], str(pathlib.Path(m["manifest_path"]).parent)))
    return took, programs


def run(program, cwd):
    """(seconds of the whole program, {test: seconds})"""
    start = time.monotonic()
    done = subprocess.run([program, "-Z", "unstable-options", "--format", "json", "--report-time"], cwd=cwd,
                          env=dict(os.environ, RUSTC_BOOTSTRAP="1"), capture_output=True, text=True)
    took = time.monotonic() - start
    tests = {}
    for line in done.stdout.splitlines():
        m = json.loads(line) if line.startswith("{") else {}
        if m.get("type") == "test" and "exec_time" in m:
            tests[m["name"]] = m["exec_time"]
        if m.get("type") == "suite" and m.get("event") == "failed":
            print(f"red: {program}", file=sys.stderr)
    return took, tests


def main():
    folder, target, out, more = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]).resolve(), sys.argv[3], sys.argv[4:]
    before = spent()
    cold, programs = build(folder, target, more)
    build_cpu = spent() - before
    again, _ = build(folder, target, more)
    result = {"build_cold_s": cold, "build_cpu_s": build_cpu, "build_again_s": again, "programs": [], "tests": []}
    before = spent()
    for name, program, cwd in programs:
        three = [run(program, cwd) for _ in range(3)]
        result["programs"].append({"name": name, "tests": len(three[0][1]), "seconds": statistics.median(t for t, _ in three)})
        for test in three[0][1]:
            times = [tests.get(test) for _, tests in three if test in tests]
            result["tests"].append({"program": name, "test": test, "seconds": statistics.median(times)})
    result["run_s"] = sum(p["seconds"] for p in result["programs"])
    result["run_cpu_s"] = (spent() - before) / 3
    result["tests"].sort(key=lambda t: -t["seconds"])
    result["programs"].sort(key=lambda p: -p["seconds"])
    with open(out, "w", encoding="utf-8") as f:
        json.dump(result, f, indent=1)
    print(f"build, cold {cold:.0f} s ({build_cpu:.0f} s of processor), again {again:.0f} s; {len(programs)} test programs, "
          f"{len(result['tests'])} tests, one after the other {result['run_s']:.0f} s ({result['run_cpu_s']:.0f} s of processor)")
    for t in result["tests"][:30]:
        print(f"{t['seconds']:8.2f}  {t['program']}  {t['test']}")


if __name__ == "__main__":
    main()
