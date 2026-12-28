"""A drawing that gives no part, for test_import.py (#201): its file has no body, says in its name and in the first line of the
report that it is no finished part, and has as many views and sizes as that line promises. Original code."""

import json
import zipfile


def is_refused(host, name, path, why, measure, sizes):
    saved = host.scratch / "refused.sc"
    reply, (measured, listed, _) = host.open(path, measure, sizes, ("file.save", {"path": str(saved)}))
    report, count = reply["loss_report"], len(listed["parameters"])
    said, line = report["items"][0]["title"], report["summary"]
    assert said == f"No part: {why}." and "There is no part yet" in line and " Next: " in line, (name, report)
    assert not measured["bodies"], name
    with zipfile.ZipFile(saved) as parts:
        design = json.loads(parts.read("document.json"))
    assert design["name"].startswith("NOT A FINISHED PART"), (name, design["name"])
    views = sum(f["type"] == "sketch" and "view " in f["name"].lower() for f in design["features"])
    for n, words in ((count, f"{count} size"), (views, f"sketches of {views} view")):
        assert (words in line) == (n > 0), (name, words, line)
    print(f"{name}: {said} {views} views and {count} sizes", flush=True)
