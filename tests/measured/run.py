"""Runs the finder on the cases of the trial (#143) and reads its answers. The finder is the program
`measured/target/release/measured`; this file shares no code with it.
Provenance: original."""
import os
import subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FINDER = ROOT / "measured" / "target" / "release" / "measured"
JOBS = 4


def split(text):
    """The cases of a file, each with its name."""
    cases = []
    for block in text.split("\nend\n"):
        block = block.strip()
        if block:
            cases.append((block.split("\n", 1)[0][5:], block))
    return cases


def ask(cases, more=None):
    """cases: (name, text). more: name -> lines to add. Out: name -> answer."""
    texts = []
    for name, text in cases:
        extra = (more or {}).get(name, [])
        texts.append("\n".join([text] + extra + ["end"]))
    chunks = [texts[i::JOBS] for i in range(JOBS)]

    def one(chunk):
        if not chunk:
            return ""
        nice = lambda: os.nice(10)  # noqa: E731
        done = subprocess.run([str(FINDER)], input="\n".join(chunk) + "\n", capture_output=True, text=True, check=True,
                              preexec_fn=nice)
        return done.stdout

    with ThreadPoolExecutor(JOBS) as pool:
        out = "".join(pool.map(one, chunks))
    return read(out, [name for name, _ in cases])


def read(out, names):
    """The answers by the name of their case. A name has no blank, so the lines can be cut at blanks."""
    answers = {name: dict(sizes=[], line=[], read=[]) for name in names}
    for row in out.splitlines():
        kind, name, *rest = row.split(" ")
        answer = answers[name]
        if kind == "found":
            answer["sure"] = rest[0] == "sure"
            answer.update(dict(pair.split("=", 1) for pair in rest[1:]))
            for key in ("k", "stretch", "evidence", "lead"):
                answer[key] = float(answer[key])
            answer["others"] = [] if answer["others"] == "-" else [float(o.split(":")[0]) for o in answer["others"].split(",")]
            answer["doubts"] = [] if answer["doubts"] == "-" else answer["doubts"].split("+")
        elif kind == "size":
            *of, measured, error, neat, unit = rest
            answer["sizes"].append(dict(of=" ".join(of), measured=float(measured), error=float(error),
                                        neat=None if neat == "-" else float(neat), unit=unit))
        elif kind in ("line", "read"):
            answer[kind].append((rest[1], None if rest[2] == "-" else float(rest[2])))
        elif kind == "refused":
            answer["refused"] = " ".join(rest)
    return answers
