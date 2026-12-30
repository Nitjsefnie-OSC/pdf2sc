#!/usr/bin/env python3
"""How long SolidCraft takes to open each PDF with the packaged importer, and how much memory and fuel (#328).
python3 tools/measure/in_solidcraft.py <package folder> <out.jsonl> [--precompile] [--repeat 3] <folder or file.pdf>...

The package is what plugin/importer/package.sh makes; solidcraft-cli is taken from the PATH. Each file is opened as CI opens
it (`file.import` in a new design, a new start of the program each time), `--repeat` times, one after the other. A line of
JSON for each file: the middle of the seconds of the whole program, of `file.import` as SolidCraft times it, the most
memory of the whole program (which is SolidCraft with its kernel, not the importer alone), and what came out.

The compile cache is a new, empty folder (XDG_CACHE_HOME), so each start compiles the importer, as in CI today; with
`--precompile` it is compiled once before (`solidcraft-cli plugin precompile`), as on the computer of a person who has
opened a drawing before. SolidCraft's command line (0.77.0) does not tell how much fuel or memory the importer used, and a
lower limit in the plugin.json of a copy did not stop an import, so neither is measured here. Original code."""

import argparse
import json
import os
import pathlib
import statistics
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / "plugin/ci"), str(ROOT / "plugin/importer/ci"), str(ROOT / "tests/drawings"), str(ROOT / "tools/roundtrip")]
from test_import import Importer  # noqa: E402


class Timed(Importer):
    def timed(self, *args):
        """(seconds, most memory in MiB, stdout)"""
        self.n += 1
        settings = self.scratch / f"settings-{self.n}"
        settings.mkdir()
        start = time.monotonic()
        child = subprocess.Popen([self.cli, "--plugins-dir", str(self.plugins), "--keep-plugin-approvals", *args], stdout=subprocess.PIPE,
                                 stderr=subprocess.PIPE, env=dict(os.environ, SOLIDCRAFT_SETTINGS_DIR=str(settings)))
        out, err = child.communicate()
        took = time.monotonic() - start
        return took, out.decode("utf-8", "replace"), err.decode("utf-8", "replace")

    def open(self, script, limits=None):
        """One start: {"seconds", "import_s", "mib", "bodies", "refused"}"""
        more = ["--plugin-limits", str(limits)] if limits else []
        took, out, err = self.timed(*more, "run", str(script), "--results", "--timings")
        reply = json.loads(out) if out.strip().startswith("{") else {}
        first = (reply.get("results") or [{}])[0]
        first = first.get("result", first) if isinstance(first, dict) else {}
        times = reply.get("timings") or [{}]
        why = json.dumps(reply.get("error")) + err if not first else None
        return {"seconds": took, "import_s": times[0].get("ms", 0) / 1000, "bodies": first.get("bodies"),
                "check": str(first.get("name", "")).startswith("CHECK:"), "refused": why[:300] if why else None}


def memory(cli, plugins, settings, script):
    """The most memory of one start, MiB, by /usr/bin/time."""
    done = subprocess.run(["/usr/bin/time", "-f", "%M", cli, "--plugins-dir", str(plugins), "--keep-plugin-approvals", "run", str(script), "--results"],
                          capture_output=True, text=True, env=dict(os.environ, SOLIDCRAFT_SETTINGS_DIR=str(settings)))
    last = done.stderr.strip().splitlines()[-1:] or ["0"]
    return int(last[0]) / 1024 if last[0].isdigit() else None


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("package", type=pathlib.Path)
    ask.add_argument("out")
    ask.add_argument("where", nargs="+", type=pathlib.Path)
    ask.add_argument("--precompile", action="store_true")
    ask.add_argument("--repeat", type=int, default=3)
    said = ask.parse_args()
    files = sorted(f for w in said.where for f in ([w] if w.is_file() else w.rglob("*.pdf")))
    with tempfile.TemporaryDirectory() as scratch, open(said.out, "a", encoding="utf-8") as out:
        scratch = pathlib.Path(scratch)
        os.environ["XDG_CACHE_HOME"] = str(scratch / "cache")
        host = Timed("solidcraft-cli", said.package.resolve(), scratch / "host")
        if said.precompile:
            done = host.call("plugin", "precompile", "pdf2sc-open")
            assert done.returncode == 0, done.stderr
        empty = scratch / "empty.json"
        empty.write_text(json.dumps({"commands": []}), encoding="utf-8")
        start = statistics.median(host.timed("run", str(empty), "--results")[0] for _ in range(5))
        out.write(json.dumps({"start_s": start, "precompiled": said.precompile}) + "\n")
        for path in files:
            script = scratch / "script.json"
            script.write_text(json.dumps({"commands": [{"command": "file.import", "params": {"path": str(path.resolve())}}]}), encoding="utf-8")
            runs = [host.open(script) for _ in range(said.repeat)]
            row = {"file": str(path), "seconds": statistics.median(r["seconds"] for r in runs), "import_s": statistics.median(r["import_s"] for r in runs),
                   "slowest": max(r["seconds"] for r in runs), "bodies": runs[0]["bodies"], "check": runs[0]["check"], "refused": runs[0]["refused"]}
            host.n += 1
            settings = scratch / f"host/settings-{host.n}"
            settings.mkdir()
            row["program_mib"] = memory(host.cli, host.plugins, settings, script)
            out.write(json.dumps(row) + "\n")
            out.flush()


if __name__ == "__main__":
    main()
