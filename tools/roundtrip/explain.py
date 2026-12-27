"""A first look at the lines of the views, before anything is built (#8): a line at a place that no outline and no round
has is a pocket, a rib or a step that the builder does not know. This asks only where a line lies, and names the reason.
Whether each line also runs as far as it should is asked of the built part, in looks.py. Original code."""

import math

from linework import NotBuilt, near, whole
from places import RUNS


def explained(solver, views, loops, view, windows):
    """Every straight line inside a view has to be a step that the outline of another view shows."""
    loop = loops[id(view)]
    rim = [] if isinstance(loop, dict) else [p for p, _, _ in loop]
    for a, b in view.lines:
        k = 0 if near(a[0], b[0], 0.05) else 1 if near(a[1], b[1], 0.05) else None
        if on_rim(loop, rim, a, b):
            continue
        if (a, b) in windows:
            continue
        shown = False
        if k is not None:
            axis, at = solver.on(view, k, a[k])
            for w in views:
                for j in (0, 1):
                    if w is not view and RUNS[w.role][j][0] == axis and not isinstance(loops[id(w)], dict):
                        shown = shown or any(near(solver.on(w, j, p[j])[1], at, 0.5) for p, _, _ in loops[id(w)])
        if not shown:
            raise NotBuilt("lines inside a view: a pocket, a rib or a step that no outline shows")


def on_rim(loop, rim, a, b):
    if isinstance(loop, dict):
        return False
    middle = ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
    for i, p in enumerate(rim):
        q = rim[(i + 1) % len(rim)]
        long = math.dist(p, q)
        if loop[i][1] is None and long and all(abs((c[0] - p[0]) * (q[1] - p[1]) - (c[1] - p[1]) * (q[0] - p[0])) / long < 0.4 for c in (a, b)) and -0.5 < ((middle[0] - p[0]) * (q[0] - p[0]) + (middle[1] - p[1]) * (q[1] - p[1])) / long < long + 0.5:
            return True
    return False


def hidden_too(solver, views, loops, floors, windows=()):
    """The same for the dashed lines: each is the side of a round, a corner of an outline or the floor
    of a hole, or a corner of a window. `windows`: (view, corners). `floors`: (axis, sign, place counted towards the eye, (low, high) of the part that way)."""
    for view in views:
        for a, b in view.dashed:
            k = 0 if near(a[0], b[0], 0.05) else 1 if near(a[1], b[1], 0.05) else None
            if k is None:
                raise NotBuilt("a dashed line that goes aslant")
            axis, at = solver.on(view, k, a[k])
            places = []
            for w in views:
                for j in (0, 1):
                    if RUNS[w.role][j][0] != axis:
                        continue
                    here = [c["centre"][j] + s * c["radius"] for c in w.arcs for s in (-1, 1) if w is not view]
                    if not isinstance(loops[id(w)], dict):
                        here += [p[j] for p, _, _ in loops[id(w)]]
                    here += [p[j] for v, corners in windows if v is w for p in corners]
                    places += [solver.on(w, j, p)[1] for p in here]
            for deep, sign, floor, (low, high) in floors:
                if deep == axis:
                    share = (floor - low) / (high - low)
                    places.append((share if sign > 0 else 1 - share) * view.size[k])
            if not any(near(p, at, 0.6) for p in places):
                raise NotBuilt("dashed lines that no round and no outline explains")
