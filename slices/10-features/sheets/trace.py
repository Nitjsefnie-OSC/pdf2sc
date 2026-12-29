"""The true page of a made-up sheet (#317): each line and each round with its pen, taken down while the sheet is drawn, so that the
slice gets what slice 1 would hand on if it read the sheet without a fault. Places are points from the top left corner, y down, as
in the labels. The idea of a paper that keeps what is drawn on it is that of `Traced` in tests/sheets/steps_run.py (branch
issue-266-steps); there it keeps the outlines only. Original code, no packages.
"""

import contextlib
import math
import pathlib
import sys


def maker(folder):
    """The module make.py of the made-up sheets in this folder (tests/sheets of a checkout)."""
    folder = str(pathlib.Path(folder).resolve())
    if folder not in sys.path:
        sys.path.insert(0, folder)
    import make  # noqa: PLC0415
    return make


def kind(dash):
    """none, dash or chain: one length of dashes is a hidden line, two are a centre line (as the reader's pen.rs tells them apart)."""
    marks = sorted({float(n) for n in dash.split()[::2]}) if dash else []
    return "none" if not marks else "dash" if len(marks) == 1 else "chain"


@contextlib.contextmanager
def tracing():
    """While this holds, each sheet of make.py has `drawn`: {"lines": [...], "arcs": [...]}. Call `maker` first."""
    import paper  # noqa: PLC0415  (found beside make.py)
    base, sheet = paper.pen.Sheet, paper.Paper
    before = base.line, base.arc, sheet.path

    def room(s):
        if not hasattr(s, "drawn"):
            s.drawn = {"lines": [], "arcs": []}
        return s.drawn

    def line(s, x1, y1, x2, y2, width=0.35, dash=""):
        room(s)["lines"].append({"a": s.shown(x1, y1), "b": s.shown(x2, y2), "width": round(width, 2), "dash": kind(dash)})
        before[0](s, x1, y1, x2, y2, width, dash)

    def arc(s, x, y, r, start=0, end=360, width=1.0, dash="", force=None):
        # On the page y goes down, so the arc runs the other way round: from -end to -start.
        room(s)["arcs"].append({"centre": s.shown(x, y), "radius": round(r * s.printed, 3), "from": -end, "sweep": end - start,
                                "width": round(width, 2), "dash": kind(dash)})
        before[1](s, x, y, r, start, end, width, dash, force)

    def path(s, points, width, close=False, fill=False, dash=""):
        if not fill:
            ends = list(points) + ([points[0]] if close else [])
            for p, q in zip(ends, ends[1:]):
                if math.dist(p, q) > 1e-9:
                    room(s)["lines"].append({"a": s.shown(*p), "b": s.shown(*q), "width": round(width, 2), "dash": kind(dash)})
        before[2](s, points, width, close, fill, dash)

    base.line, base.arc, sheet.path = line, arc, path
    try:
        yield
    finally:
        base.line, base.arc, sheet.path = before


def page_of(s):
    """The true page of a sheet that was drawn while `tracing` held."""
    drawn = getattr(s, "drawn", {"lines": [], "arcs": []})
    return {"width": s.width, "height": s.height, **drawn}


def traced(make, part, style, seed=0):
    """(the true page, the labels, the truth) of one sheet."""
    with tracing():
        s, truth = make.sheet(part, style, seed)
    return page_of(s), s.labels, truth


if __name__ == "__main__":
    import json
    page, labels, truth = traced(maker(sys.argv[1]), sys.argv[2], sys.argv[3], int(sys.argv[4]) if len(sys.argv) > 4 else 0)
    print(json.dumps({"page": page, "labels": labels, "truth": truth}, ensure_ascii=False))
