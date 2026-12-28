"""A drawing that gives no part, for test_import.py (#201): its file has no body, says in its name and in the first line of the
report that it is no finished part, and has as many views and sizes as that line promises. Original code."""

import json
import zipfile

from only_end import in_the_file, without_unit


def is_refused(host, name, path, why, measure, sizes):
    saved = host.scratch / "refused.sc"
    steps = measure, sizes, ("component.list", {}), ("file.save", {"path": str(saved)})
    reply, (measured, listed, tree, _) = host.open(path, *steps)
    report, count = reply["loss_report"], len(without_unit(name, listed))
    said, line = report["items"][0]["title"], report["summary"]
    assert said == f"No part: {why}." and "There is no part yet" in line and " Next: " in line, (name, report)
    assert not measured["bodies"], name
    with zipfile.ZipFile(saved) as parts:
        design = json.loads(parts.read("document.json"))
    assert in_the_file(saved)[0] in ("mm", "inches"), name
    # Before the save: a saved design is called after its file. The sketches keep their names.
    assert tree["components"][0]["name"].startswith("NOT A FINISHED PART"), (name, tree)
    names = [f["name"] for f in design["features"] if f["type"] == "sketch" and "view " in f["name"].lower()]
    views = len(names)
    assert all("(no part)" in n for n in names), (name, names)
    for n, words in ((count, f"{count} size"), (views, f"sketches of {views} view")):
        assert (words in line) == (n > 0), (name, words, line)
    print(f"{name}: {said} {views} views and {count} sizes", flush=True)
