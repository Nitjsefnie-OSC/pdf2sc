"""Projects a part of boxes and rounds into a view, and reads the lines that a sheet of this folder draws (#360).
It shares no code with the scripts that draw the sheets: it reads the stored PDF.
Provenance: original code, no packages; views after the usual rules of first and third angle projection.

A part lies with x to the right, y up and z to the back, its front at the smallest z. It is a list of steps:
("+" or "-", solid), a solid being ("box", (x0, y0, z0), (x1, y1, z1)) or ("round", axis, (a, b), diameter, low, high),
where (a, b) is the middle in the two other axes, in the order x, y, z.
"""

import math
import re

STEP = 0.5  # mm between two looks at the part; the sizes of the sheets are whole numbers
NEAR = 0.6  # mm that a drawn line may lie beside its edge
MM = 72 / 25.4
# side: (the axis to the right, its sign, the axis up, the axis of the look, its sign)
SIDES = {"front": (0, 1, 1, 2, 1), "right": (2, 1, 1, 0, -1), "left": (2, -1, 1, 0, 1), "top": (0, 1, 2, 1, -1)}


def span(solid, point, axis):
    """Where a ray along `axis` through `point` is inside one solid: (from, its surface, to, its surface)."""
    if solid[0] == "box":
        _, low, high = solid
        if all(low[i] < point[i] < high[i] for i in range(3) if i != axis):
            return low[axis], ("flat", low[axis]), high[axis], ("flat", high[axis])
        return None
    _, along, middle, wide, low, high = solid
    others = [i for i in range(3) if i != along]
    if along == axis:
        inside = math.dist([point[i] for i in others], middle) < wide / 2
        return (low, ("flat", low), high, ("flat", high)) if inside else None
    if not low < point[along] < high:
        return None
    k = others.index(axis)
    off = point[others[1 - k]] - middle[1 - k]
    if abs(off) >= wide / 2:
        return None
    half = math.sqrt(wide * wide / 4 - off * off)
    skin = ("round", along, tuple(middle), wide)
    return middle[k] - half, skin, middle[k] + half, skin


def inside(part, point, axis):
    """All pieces of the part on one ray, in order: [(from, surface, to, surface)]."""
    pieces = []
    for sign, solid in part:
        if not (new := span(solid, point, axis)):
            continue
        a, skin_a, b, skin_b = new
        rest = []
        for p, skin_p, q, skin_q in pieces:
            if q < a or p > b or sign == "-" and (q == a or p == b):
                rest.append((p, skin_p, q, skin_q))
            elif sign == "+":
                if p < a:
                    a, skin_a = p, skin_p
                if q > b:
                    b, skin_b = q, skin_q
            else:
                if p < a:
                    rest.append((p, skin_p, a, skin_a))
                if q > b:
                    rest.append((b, skin_b, q, skin_q))
        pieces = sorted(rest + [(a, skin_a, b, skin_b)] if sign == "+" else rest)
    return pieces


def bounds(part):
    low, high = [math.inf] * 3, [-math.inf] * 3
    for sign, solid in part:
        if sign == "-":
            continue
        if solid[0] == "box":
            a, b = solid[1:]
        else:
            _, along, middle, wide, start, end = solid
            a, b = [m - wide / 2 for m in middle], [m + wide / 2 for m in middle]
            a.insert(along, start)
            b.insert(along, end)
        low = [min(p) for p in zip(low, a)]
        high = [max(p) for p in zip(high, b)]
    return low, high


def looks(part, side):
    """Each ray of a view: (column, row) -> the pieces on it; and the place of ray (0, 0) in the view."""
    right, sign, up, axis, _ = SIDES[side]
    low, high = bounds(part)
    ends = sorted((sign * low[right], sign * high[right]))
    u0, v0 = ends[0] - STEP / 2, low[up] - STEP / 2
    rays = {}
    for i in range(round((ends[1] - ends[0]) / STEP) + 2):
        for j in range(round((high[up] - low[up]) / STEP) + 2):
            point = [0.0] * 3
            point[right], point[up] = sign * (u0 + i * STEP), v0 + j * STEP
            rays[i, j] = inside(part, point, axis)
    return rays, (u0, v0)


def edges(part, side):
    """The places of the edges that are seen and of those that are hidden, in mm of the view."""
    rays, (u0, v0) = looks(part, side)
    way = SIDES[side][4]
    skins = {k: [s for p in pieces[::way] for s in (p[1], p[3])[::way]] for k, pieces in rays.items()}
    seen, hidden = [], []
    for (i, j), here in skins.items():
        for di, dj in ((1, 0), (0, 1)):
            there = skins.get((i + di, j + dj))
            if there is None or here == there:
                continue
            place = (u0 + (i + di / 2) * STEP, v0 + (j + dj / 2) * STEP)
            (seen if here[:1] != there[:1] else hidden).append(place)
    return seen, hidden


def pieces_of(part):
    """In how many pieces the part falls: 1 for a part that can exist."""
    rays, _ = looks(part, "front")
    group = {(k, n): (k, n) for k, found in rays.items() for n in range(len(found))}

    def top(x):
        while group[x] != x:
            group[x] = x = group[group[x]]
        return x

    for (i, j), found in rays.items():
        for next_to in ((i + 1, j), (i, j + 1)):
            for n, a in enumerate(found):
                for m, b in enumerate(rays.get(next_to, ())):
                    if min(a[2], b[2]) > max(a[0], b[0]):
                        group[top(((i, j), n))] = top((next_to, m))
    return len({top(x) for x in group})


# The sheet

PATH = re.compile(r"([\d.]+) w \[([\d. ]*)\] 0 d (.*) S")
WORDS = re.compile(r"BT /F1 \S+ Tf \S+ \S+ \S+ \S+ (\S+) (\S+) Tm \((.*)\) Tj ET")


def drawn(path):
    """The edges that a sheet draws, each as (dashed, points in points of the page); and its words with their place."""
    strokes, words = [], []
    for row in path.read_text(encoding="cp1252").split("\n"):
        if found := WORDS.fullmatch(row):
            words.append((float(found[1]), float(found[2]), found[3]))
        elif (found := PATH.fullmatch(row)) and (found[1] == "1.0" or found[2] == "4 2"):  # thick, or the strokes of a hidden edge
            numbers = [float(n) for n in re.findall(r"-?\d+\.\d+", found[3])]
            points = list(zip(numbers[0::2], numbers[1::2]))
            if found[3].endswith(" c"):  # a whole circle: each third point lies on it
                xs, ys = zip(*points[::3])
                x, y, r = (min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2, (max(xs) - min(xs)) / 2
                points = [(x + r * math.cos(math.radians(a)), y + r * math.sin(math.radians(a))) for a in range(0, 361, 2)]
            strokes.append((found[2] == "4 2", points))
    return strokes, words


def dots(points):
    """Places along a line, close to each other."""
    out = []
    for (x0, y0), (x1, y1) in zip(points, points[1:]):
        n = max(1, math.ceil(math.hypot(x1 - x0, y1 - y0) / (STEP / 2)))
        out += [(x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n) for i in range(n + 1)]
    return out


def away(places, others):
    """The places that have none of the others near them."""
    cells = {}
    for p in others:
        cells.setdefault((math.floor(p[0]), math.floor(p[1])), []).append(p)
    return [p for p in places if not any(
        math.dist(p, q) <= NEAR for i in (-1, 0, 1) for j in (-1, 0, 1)
        for q in cells.get((math.floor(p[0]) + i, math.floor(p[1]) + j), ()))]
