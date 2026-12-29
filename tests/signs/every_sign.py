"""The tiny tests of all signs (#311), by the run of finish.py. Without --all: one of twelve and in seconds, for each pull request.
Usage: python3 tests/signs/every_sign.py <built page> <example program "sizes" of reader/> [--all] [--write] [--show <words of a name>]
Original code, no packages.
"""

import json
import sys
import types

import every_cases
import every_judge
import finish
import signs
from every_known import WHY, why

KNOWN = signs.HERE / "known-every.json"
RESULTS = signs.HERE.parents[1] / "target/signs/every.json"


def row_of(c):
    family = signs.rows()[c["sign"]]["family"] if c["sign"] else "no sign"
    return f"{family}, {c['door']}: {c['part']}"


class Known:
    """The list of what is known as finish.py wants it, one test under its name; in the file there is one line for each sign under a cause."""

    def __init__(self, names):
        self.names = names  # only what was run can be held against it

    def read_text(self, encoding):
        out = {}
        for cause, group in json.loads(KNOWN.read_text(encoding=encoding)).items():
            tests = {f"{sign or 'no sign'}, {rest}": is_now.split(": ", 1) for sign, some in group["tests"].items() for rest, is_now in some.items()}
            out[cause] = {"says": group["says"], "tests": {name: is_now for name, is_now in tests.items() if name in self.names}}
        return json.dumps(out)

    def write_text(self, text, encoding):
        lines = []
        for cause, group in json.loads(text).items():
            by_sign = {}
            for name, is_now in group["tests"].items():
                sign, rest = name.split(", ", 1)
                by_sign.setdefault(sign, {})[rest] = ": ".join(is_now)
            tests = ",\n".join(f"  {json.dumps(sign)}: {json.dumps(some, ensure_ascii=False)}" for sign, some in by_sign.items())
            lines.append(f"{json.dumps(cause)}: {{\n \"says\": {json.dumps(group['says'], ensure_ascii=False)},\n \"tests\": {{\n{tests}}}}}")
        KNOWN.write_text("{\n" + ",\n".join(lines) + "\n}\n", encoding=encoding)


def main():
    everything = "--all" in sys.argv
    sys.argv = [a for a in sys.argv if a != "--all"]
    if "--write" in sys.argv and not everything:
        sys.exit("--write needs --all")
    chosen = every_cases.every() if everything else every_cases.small()
    finish.main(types.SimpleNamespace(every=lambda: chosen, pages="every_page", judges=every_judge.JUDGES, row=row_of, misread=every_judge.is_misread, whys=WHY, why=why,
                                      known=Known({c["name"] for c in chosen}), results=RESULTS))


if __name__ == "__main__":
    main()
