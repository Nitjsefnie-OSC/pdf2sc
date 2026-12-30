"""Books of samples for the trial "sizes from the lines" (#143): one part on many sheets, each with what the finder was
given, what is true, and below it what a person would read. For looking at, not for judging.

    python3 -I tests/measured/book.py target/measured plate-a angle-fr-a shaft-in-a     # target/measured/books/<part>.html

Provenance: original. It shares no code with the finder: it gives each case to the command line tool with `--say`."""
import html
import json
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import run  # noqa: E402

FACTORS = ["one", "fit", "step", "random", "random2", "apart"]
# Of each factor: the best sheet, a coarse scan, a silent title block, and one that states a wrong scale.
SHEETS = [("vector", "scale-and-unit"), ("scan200", "scale-and-unit"), ("vector", "none"), ("vector", "wrong-scale")]
WIDE = 300
STYLE = """body{font:14px/1.4 sans-serif;margin:24px;color:#222}h1{font-size:20px}h2{font-size:16px;margin-top:32px}
.row{display:flex;flex-wrap:wrap;gap:16px}.card{width:320px;border:1px solid #bbb;border-radius:4px;padding:8px}
.given{color:#555;font-size:12px}.true{font-size:12px;margin:4px 0}.said{margin:6px 0}.note{font-size:12px;margin:0;padding-left:18px}
.right{border-left:6px solid #2a7}.asked{border-left:6px solid #d90}.wrong{border-left:6px solid #c22}
table{border-collapse:collapse;font-size:12px}td,th{border:1px solid #ccc;padding:2px 6px;text-align:left}
svg{background:#fafafa;border:1px solid #ddd}"""


def picture(text):
    """What the finder was given, as a sketch: the page, the frame, each row of edges, the circles, the lone lengths."""
    page, frame, across, up, rounds, lone = None, None, [], [], [], []
    for line in text.splitlines():
        words = line.split()
        if words[0] == "paper":
            page = [float(w) for w in words[1:3]]
        elif words[0] == "frame":
            frame = [float(w) for w in words[1:3]]
        elif words[0] == "edges":
            (across if words[1] == "across" else up).append([float(w) for w in words[2:]])
        elif words[0] == "round":
            rounds.append([float(w) for w in words[1:3]])
        elif words[0] == "lone":
            lone.append(float(words[2]))
    page = page or [297.0, 210.0]
    s = WIDE / page[0]
    out = [f'<svg width="{WIDE}" height="{page[1] * s:.0f}" viewBox="0 0 {page[0]:.1f} {page[1]:.1f}">',
           f'<rect width="{page[0]:.1f}" height="{page[1]:.1f}" fill="white" stroke="#999" stroke-width="{0.6 / s:.2f}"/>']
    if frame:
        x, y = (page[0] - frame[0]) / 2, (page[1] - frame[1]) / 2
        out.append(f'<rect x="{x:.1f}" y="{y:.1f}" width="{frame[0]:.1f}" height="{frame[1]:.1f}" fill="none" stroke="#222" '
                   f'stroke-width="{1.2 / s:.2f}"/>')
    pen = f'stroke="#06c" stroke-width="{1 / s:.2f}"'
    band = page[1] / 8
    for n, places in enumerate(across):
        top = band * (1 + 1.3 * n)
        out += [f'<line x1="{x:.2f}" x2="{x:.2f}" y1="{top:.1f}" y2="{top + band:.1f}" {pen}/>' for x in places]
    for n, places in enumerate(up):
        left = page[0] * (0.62 + 0.12 * n)
        out += [f'<line y1="{y:.2f}" y2="{y:.2f}" x1="{left:.1f}" x2="{left + page[0] / 10:.1f}" {pen}/>' for y in places]
    x = page[0] * 0.1
    for wide, high in rounds:
        out.append(f'<ellipse cx="{x + wide / 2:.1f}" cy="{page[1] * 0.8:.1f}" rx="{wide / 2:.2f}" ry="{high / 2:.2f}" fill="none" {pen}/>')
        x += wide + 6
    for long in lone:
        out.append(f'<line x1="{x:.1f}" x2="{x:.1f}" y1="{page[1] * 0.85:.1f}" y2="{page[1] * 0.85 - long:.1f}" {pen}/>')
        x += 8
    return "\n".join(out + ["</svg>"])


def said(name, text):
    """The answer of the tool with its words: the first line, the rows, the notes, and the verdicts of each size."""
    done = subprocess.run([str(run.FINDER), "--say"], input=text + "\nend\n", capture_output=True, text=True, check=True)
    out = {"found": "", "said": [], "note": [], "line": [], "read": []}
    for line in done.stdout.splitlines():
        kind, _, rest = line.partition(" ")
        rest = rest.removeprefix(name).strip()
        if kind == "found":
            out["found"] = rest
        elif kind in out:
            out[kind].append(rest)
    return out


def card(name, text, truth):
    answer = said(name, text)
    words = dict(w.split("=", 1) for w in answer["found"].split()[1:] if "=" in w)
    sure = answer["found"].startswith("sure")
    k = float(words.get("k", "nan"))
    close = abs(k / truth["k"] - 1) <= 0.01 and abs(float(words.get("stretch", "1")) / truth["stretch"] - 1) <= 0.01
    kind = "asked" if not sure else "right" if close else "wrong"
    label = {"asked": "asked", "right": "sure and right", "wrong": "SURE AND WRONG"}[kind]
    true = f"True: factor {truth['k']:.4f} (scale {truth['scale']:g}, printed at {truth['print']:.4f}"
    true += f", {100 * (truth['stretch'] - 1):+.1f} % up)" if truth["stretch"] != 1 else ")"
    if truth["title"] == "wrong scale":
        true += f". The title block says {truth['said']:g}"
    rows = "".join(f'<p class="said">{html.escape(row)}</p>' for row in answer["said"])
    notes = "".join(f"<li>{html.escape(n)}</li>" for n in answer["note"])
    sizes = ""
    if answer["read"]:
        cells = []
        for n, dim in enumerate(truth["dims"]):
            line = answer["line"][n].split(" ", 1)[1] if n < len(answer["line"]) else ""
            both = answer["read"][n].split(" ", 1)[1] if n < len(answer["read"]) else ""
            cells.append(f"<tr><td>{dim['value']:g}</td><td>{html.escape(dim['read']) or '&nbsp;'}</td><td>{html.escape(line)}</td>"
                         f"<td>{html.escape(both)}</td></tr>")
        sizes = ("<table><tr><th>true size</th><th>text as read</th><th>lines alone</th><th>both</th></tr>"
                 + "".join(cells) + "</table>")
    return (f'<div class="card {kind}"><div class="given">{html.escape(name)}: {truth["sheet"]}, title block: {truth["title"]}, '
            f'frame: {truth["frame"]}</div>{picture(text)}<div class="true">{html.escape(true)}</div>'
            f"<b>{label}</b>{rows}<ul class=\"note\">{notes}</ul>{sizes}</div>")


def book(out_dir, part, cases, texts, truths):
    parts = [f"<!doctype html><meta charset=\"utf-8\"><title>{part}: sizes from the lines</title><style>{STYLE}</style>",
             f"<h1>{html.escape(part)}: the same part on many sheets</h1>",
             "<p>Blue: the edges, circles and lone lengths that the finder was given, each row of edges in a band of its own. "
             "Black: the frame. Below each: what is true, and what a person would read. Green: sure and right. Yellow: asked. "
             "Red: sure and wrong.</p>"]
    for factor in FACTORS:
        parts.append(f"<h2>Factor: {factor}</h2><div class=\"row\">")
        for sheet, title in SHEETS:
            name = f"{part}.{factor}.{sheet}.{title}"
            parts.append(card(name, cases[name], truths[name]))
        parts.append("</div>")
    parts.append("<h2>With the texts of a scan of 100 dots per inch</h2><div class=\"row\">")
    for factor in FACTORS[:4]:
        name = f"{part}.{factor}.scan100.scale-and-unit"
        parts.append(card(name, texts[name], truths[name]))
    parts.append("</div>")
    path = out_dir / "books" / f"{part}.html"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(parts))
    return path


def main():
    if len(sys.argv) < 3:
        print(__doc__)
        return 2
    out_dir = Path(sys.argv[1])
    truths = json.loads((out_dir / "truth.json").read_text())
    cases = dict(run.split((out_dir / "cases.txt").read_text()))
    texts = dict(run.split((out_dir / "texts.txt").read_text()))
    for part in sys.argv[2:]:
        if f"{part}.one.vector.none" not in cases:
            print(f"No part is called {part}.")
            return 2
        print(book(out_dir, part, cases, texts, truths))
    return 0


if __name__ == "__main__":
    sys.exit(main())
