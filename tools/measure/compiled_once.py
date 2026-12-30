#!/usr/bin/env python3
"""What the tests in SolidCraft would gain if the plugin were compiled once (#328).
python3 tools/measure/compiled_once.py <package folder> [--times 3] -- <a test command of the CI, with its arguments>

solidcraft-cli compiles a plugin at each start, unless `solidcraft-cli plugin precompile` has put it into the compile
cache. The cache is in XDG_CACHE_HOME. The command is run `--times` with an empty cache (as CI does today) and as often
with a cache that holds the compiled plugin; the seconds of each run, those of processor (they hardly change when the
computer is busy) and the middle of both are printed. The package is
the importer's (pdf2sc-open) or the plugin's (pdf2sc). `{scratch}` in the command becomes a new empty folder for each run.
Original code."""

import json
import os
import pathlib
import resource
import statistics
import subprocess
import sys
import tempfile
import time


def compiled(package, cache, scratch):
    """Installs the package in a folder of its own and compiles it into the cache."""
    name = json.loads((package / "plugin.json").read_text(encoding="utf-8"))["id"]
    plugin = scratch / "package" / name
    plugin.mkdir(parents=True)
    for file in package.iterdir():
        if file.is_file():
            (plugin / file.name).write_bytes(file.read_bytes())
    for icon in (package / "icons").glob("*") if (package / "icons").is_dir() else []:
        (plugin / "icons").mkdir(exist_ok=True)
        (plugin / "icons" / icon.name).write_bytes(icon.read_bytes())
    zipped = scratch / f"{name}.zip"
    subprocess.run([sys.executable, "-m", "zipfile", "-c", str(zipped), str(plugin)], check=True)
    env = dict(os.environ, XDG_CACHE_HOME=str(cache), SOLIDCRAFT_SETTINGS_DIR=str(scratch / "settings"))
    cli = ["solidcraft-cli", "--plugins-dir", str(scratch / "plugins"), "--keep-plugin-approvals"]
    (scratch / "plugins").mkdir()
    (scratch / "settings").mkdir()

    def run(*args):
        done = subprocess.run([*cli, *args], capture_output=True, text=True, env=env)
        assert done.returncode == 0, done.stderr
        return done.stdout

    seen = json.loads(run("exec", "plugin.install", json.dumps({"path": str(zipped), "dry_run": True})))
    run("exec", "plugin.install", json.dumps({"path": str(zipped), "approval": seen["approval"], "archive": seen["archive"], "approve": {}}))
    print(run("plugin", "precompile", name).strip())


def main():
    package = pathlib.Path(sys.argv[1]).resolve()
    command = sys.argv[sys.argv.index("--") + 1:]
    times = int(sys.argv[sys.argv.index("--times") + 1]) if "--times" in sys.argv else 3
    with tempfile.TemporaryDirectory() as scratch:
        scratch = pathlib.Path(scratch)
        compiled(package, scratch / "with", scratch / "install")
        (scratch / "empty").mkdir()
        took, cpu = {"empty": [], "with": []}, {"empty": [], "with": []}
        spent = lambda: sum(resource.getrusage(resource.RUSAGE_CHILDREN)[:2])
        for n in range(times):
            for cache in ("empty", "with"):
                folder = scratch / f"run-{cache}-{n}"
                folder.mkdir()
                start, before = time.monotonic(), spent()
                done = subprocess.run([c.replace("{scratch}", str(folder)) for c in command], capture_output=True, text=True,
                                      env=dict(os.environ, XDG_CACHE_HOME=str(scratch / cache)))
                took[cache].append(time.monotonic() - start)
                cpu[cache].append(spent() - before)
                print(f"{cache}: {took[cache][-1]:.1f} s, {cpu[cache][-1]:.1f} s of processor, ended with {done.returncode}", flush=True)
        a, b = statistics.median(took["empty"]), statistics.median(took["with"])
        print(f"middle: compiled at each start {a:.1f} s, compiled once {b:.1f} s, saved {a - b:.1f} s ({100 * (a - b) / a:.0f} %)")
        a, b = statistics.median(cpu["empty"]), statistics.median(cpu["with"])
        print(f"middle, seconds of processor: {a:.1f} and {b:.1f}, saved {a - b:.1f} ({100 * (a - b) / a:.0f} %)")


if __name__ == "__main__":
    main()
