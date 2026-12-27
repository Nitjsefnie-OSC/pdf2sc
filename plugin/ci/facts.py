"""Temporary: which tolerances solidcraft-cli refuses, and how the unit of a design is set. Original code."""
import json
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor


def run(steps):
    with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as f:
        json.dump({"commands": [{"command": c, "params": p} for c, p in steps]}, f)
    done = subprocess.run([sys.argv[1], "run", f.name, "--results"], capture_output=True, text=True, check=False)
    return done.stdout, done.stderr


first = json.loads(run([("sketch.create", {"plane": "XY"}), ("sketch.circle.center", {"center": "origin", "diameter": "3 mm"})])[0])
ID = first[-1]["result"]["created"]["dimensions"][0] if "result" in first[-1] else first[-1]["created"]["dimensions"][0]
print("id", ID)


def circle(wide, tolerance, **more):
    out, error = run([("sketch.create", {"plane": "XY"}), ("sketch.circle.center", {"center": "origin", "diameter": f"{wide} mm"}),
                      ("sketch.dimension_tolerance", {"dimension": ID, "tolerance": tolerance, **more})])
    return f"{wide} {tolerance}: " + (("REFUSED " + error.strip()[-200:]) if error.strip() else " ".join(out.split())[-170:])


CASES = [(w, {"fit": f"H{g}"}) for w in (0.3, 0.9, 1, 3, 10, 500, 501, 3150, 3151, 9000) for g in (1, 5, 7, 11, 13, 14, 18)]
CASES += [(3, {"plus": 5, "minus": 5}), (3, {"plus": 0.1, "minus": 3}), (3, {"plus": 1e-6, "minus": 0}), (3, {"plus": 1e-7, "minus": 1e-7}), (3, {"plus": 900000, "minus": 0}),
          (3, {"plus": -0.1, "minus": 0.2}), (3, {"plus": 0.2, "minus": -0.1}), (3, {"plus": 0.1, "minus": -0.1}), (3, {"plus": 0, "minus": 0.1})]
with ThreadPoolExecutor(4) as pool:
    for line in pool.map(lambda c: circle(*c), CASES):
        print(line, flush=True)
