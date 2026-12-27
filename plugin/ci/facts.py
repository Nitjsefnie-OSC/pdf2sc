"""What SolidCraft does with a tolerance on a sketch dimension: python3 -I facts.py <solidcraft-cli> <scratch folder>

It prints what each command replies, so that the plugin goes by what was tried and not by what somebody remembers.
Made-up shapes only. Original code against SolidCraft's commands, as its own guide describes them."""
import json
import os
import pathlib
import subprocess
import sys

CLI, SCRATCH = sys.argv[1], pathlib.Path(sys.argv[2])
SCRATCH.mkdir(parents=True, exist_ok=True)
PARAMETERS = [("parameters.add", {"name": n, "expression": e}) for n, e in
              (("w", "2.500 in"), ("h", "1 1/4 in"), ("d", ".625 in"), ("x", ".0005 in"))]
OUTLINE = [["0 mm", "0 mm"], ["w", "0 mm"], ["w", "h"], ["0 mm", "h"], ["0 mm", "0 mm"]]


def call(*args):
    settings = SCRATCH / "settings"
    settings.mkdir(exist_ok=True)
    return subprocess.run([CLI, *args], capture_output=True, text=True, check=False,
                          env=dict(os.environ, SOLIDCRAFT_SETTINGS_DIR=str(settings)))


def show(title, steps, most=1500):
    print(f"\n### {title}", flush=True)
    script = SCRATCH / "script.json"
    script.write_text(json.dumps({"commands": [{"command": c, "params": p} for c, p in steps]}), encoding="utf-8")
    done = call("run", str(script), "--results")
    try:
        out = json.loads(done.stdout)
    except ValueError:
        print("no JSON:", done.stdout[:most], done.stderr[:most])
        return
    results = out.get("results", []) if isinstance(out, dict) else out
    for (command, params), reply in zip(steps, results):
        if command not in ("parameters.add", "sketch.finish"):
            print(f"{command} {json.dumps(params)}\n   -> {json.dumps(reply)[:most]}")
    if isinstance(out, dict) and out.get("error"):
        print("ERROR", json.dumps(out["error"])[:most])
    if done.returncode:
        print("exit", done.returncode, done.stderr[:most])


print(call("--version").stdout.strip())
for command in ("sketch.dimension", "sketch.dimension_tolerance"):
    listed = [line for line in call("commands").stdout.splitlines() if command in line]
    print(f"\n### {command}: {len(listed)} lines", *listed[:3], sep="\n")
    print(call("exec", "engine.describe", json.dumps({"command": command})).stdout[:9000])

PLATE = [*PARAMETERS, ("sketch.create", {"plane": "XY", "name": "Outline"}),
         ("sketch.line", {"points": OUTLINE, "infer": False})]
HOLE = ("sketch.circle.center", {"center": ["w / 2", "h / 2"], "diameter": "d"})
LOOK = [("sketch.inspect", {}), ("sketch.solve", {}), ("sketch.finish", {}), ("parameters.list", {"filter": "sketch"}),
        ("parameters.list", {"filter": "driven"})]
OWN = {"plus": 0.1, "minus": 0.05}
show("a dimension on an outline whose points are formulas", [*PLATE, ("sketch.dimension", {"entities": ["l1"], "value": "w", "tolerance": OWN}), *LOOK], 5000)
show("a circle whose diameter is a formula", [*PLATE, HOLE, *LOOK], 5000)
show("a tolerance on the dimension that the circle has", [*PLATE, HOLE, ("sketch.dimension", {"entities": ["c1"], "type": "diameter", "value": "d", "tolerance": {"fit": "H7"}}), *LOOK], 5000)
FREE = [*PARAMETERS, ("sketch.create", {"plane": "XY", "name": "Outline"}),
        ("sketch.line", {"points": ["origin", [63.5, 0], [63.5, 31.75], [0, 31.75], "origin"], "infer": True})]
WIDE = ("sketch.dimension", {"entities": ["l1"], "value": "w", "tolerance": OWN})
show("a dimension that drives", [*FREE, WIDE, *LOOK], 5000)
for given in ({"upper": 0.1, "lower": -0.05}, {"upper": 63.6, "lower": 63.4}, {"plus": 0, "minus": 0.05}, {"plus": 0.2, "minus": -0.1},
              {"plus": "0.005 in", "minus": "0.003 in"}, {"fit": "H7"}, {"plus": 0, "minus": 0}):
    show(f"tolerance {given}", [*FREE, ("sketch.dimension", {"entities": ["l1"], "value": "w", "tolerance": given}), ("sketch.inspect", {})], 3500)
for role in ("auxiliary", "exact"):
    show(f"role {role}", [*FREE, ("sketch.dimension", {"entities": ["l1"], "value": "w", "role": role}), ("sketch.inspect", {})], 3500)
