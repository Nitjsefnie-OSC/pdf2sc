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
              (("w", "2.500 in"), ("h", "1 1/4 in"), ("d", ".625 in"), ("a", "20 mm"))]
QUIET = ("parameters.add", "sketch.finish", "sketch.create")


def call(*args):
    settings = SCRATCH / "settings"
    settings.mkdir(exist_ok=True)
    return subprocess.run([CLI, *args], capture_output=True, text=True, check=False,
                          env=dict(os.environ, SOLIDCRAFT_SETTINGS_DIR=str(settings)))


def show(title, steps, *more, most=700):
    print(f"\n### {title}", flush=True)
    script = SCRATCH / "script.json"
    script.write_text(json.dumps({"commands": [{"command": c, "params": p} for c, p in steps]}), encoding="utf-8")
    done = call("run", str(script), "--results", *more)
    try:
        out = json.loads(done.stdout)
    except ValueError:
        print("no JSON:", done.stdout[:most], done.stderr[:most])
        return
    results = out.get("results", []) if isinstance(out, dict) else out
    for (command, params), reply in zip(steps, results):
        if command in QUIET:
            continue
        reply = reply.get("result", reply) if isinstance(reply, dict) else reply
        if command == "sketch.inspect":
            points = {p["id"]: p["at"] for p in reply["points"]}
            reply = {"dof": reply["dof"], "status": reply["status"], "points": points}
        print(f"{command} {json.dumps(params)}\n   -> {json.dumps(reply)[:most]}")
    if isinstance(out, dict) and out.get("error"):
        print("ERROR", json.dumps(out["error"])[:most])


print(call("--version").stdout.strip())
print("\n### commands about units and constraints")
for line in call("commands").stdout.splitlines():
    if '"id"' in line and any(word in line for word in ("sketch.constraint", '"doc.', "unit")):
        print(line.strip()[:120])

DRAW = [*PARAMETERS, ("sketch.create", {"plane": "XY", "name": "Outline"})]
OWN = {"plus": 0.127, "minus": 0.0508}


def tolerated(dimension, tolerance):
    return ("sketch.dimension_tolerance", {"dimension": dimension, "tolerance": tolerance})


def line(*points):
    return ("sketch.line", {"points": list(points), "infer": False})


def distance(a, b, way, value):
    return ("sketch.dimension", {"entities": [a, b], "type": way, "value": value})


ZERO = ["0 mm", "0 mm"]
BOTH = [distance("origin", "l2.end", "horizontal", "w"), distance("origin", "l2.end", "vertical", "h")]
END = [("sketch.inspect", {}), ("sketch.finish", {}),
       ("solid.extrude", {"sketch": "Outline", "distance": "a", "body_name": "B"}), ("inspect.measure", {})]
GROW = [("parameters.change", {"name": "w", "expression": "9 in"}), ("parameters.change", {"name": "h", "expression": ".25 in"}),
        ("inspect.measure", {}), ("sketch.dimension_tolerance", {"sketch": "Outline", "dimension": "k3"})]
show("a corner held by two dimensions, then changed",
     [*DRAW, line(ZERO, ["w", "0 mm"], [63.5, 31.75], ["0 mm", "h"], ZERO), *BOTH, tolerated("k3", OWN),
      tolerated("k4", {"plus": 0.2, "minus": -0.1}), *END, *GROW])
show("held level with a fixed corner",
     [*DRAW, line(ZERO, [63.5, 0], ["w", "h"], ["0 mm", "h"], ZERO), distance("l1.start", "l1.end", "horizontal", "w"),
      ("sketch.constraint.horizontal", {"entities": ["l1.start", "l1.end"]}), tolerated("k3", OWN), *END, *GROW])
show("from a fixed corner to a free one, not at zero",
     [*DRAW, line(["a", "a"], ["a + w", "a"], [83.5, 51.75], ["a", "a + h"], ["a", "a"]), distance("l1.start", "l2.end", "horizontal", "w"),
      distance("origin", "l2.end", "vertical", "a + h"), ("sketch.inspect", {})])
show("on the other side of zero",
     [*DRAW, line(ZERO, ["-w", "0 mm"], [-63.5, -31.75], ["0 mm", "-h"], ZERO), *BOTH, *END, *GROW])
CIRCLE = ("sketch.circle.center", {"center": [31.75, 15.875], "diameter": "d"})
show("a circle: its diameter, and its middle held by dimensions",
     [*DRAW, CIRCLE, distance("origin", "c1.center", "horizontal", "w / 2"), distance("origin", "c1.center", "vertical", "h / 2"),
      tolerated("k1", OWN), tolerated("k1", {"fit": "H7"}), ("sketch.inspect", {})])
show("a fit that does not exist", [*DRAW, CIRCLE, tolerated("k1", {"fit": "Q7"})])
show("only read", [*DRAW, CIRCLE, tolerated("k1", OWN), ("sketch.dimension_tolerance", {"dimension": "k1"})])
for role in ("auxiliary", "exact"):
    show(f"role {role}", [*DRAW, CIRCLE, ("sketch.dimension_tolerance", {"dimension": "k1", "role": role}), tolerated("k1", OWN)])
for name, params in (("doc.units", {"units": "in"}), ("doc.settings", {"units": "in"}), ("doc.set_units", {"units": "in"})):
    show(f"a design in inches by {name}", [(name, params), *DRAW, CIRCLE, tolerated("k1", {"plus": 1, "minus": 0.5}), ("sketch.inspect", {})])
saved = SCRATCH / "saved.sc"
show("saved", [*DRAW, CIRCLE, tolerated("k1", OWN), ("sketch.finish", {})], "--save", str(saved))
show("opened again", [("doc.open", {"path": str(saved)}), ("parameters.list", {}),
                      ("sketch.dimension_tolerance", {"sketch": "Outline", "dimension": "k1"})], most=2500)
