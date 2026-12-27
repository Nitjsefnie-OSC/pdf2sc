"""What a person clicks, one entry after the other on one open design, through solidcraft-cli without a window:
python3 -I clicks.py <package folder> <scratch folder> [solidcraft-cli]

`solidcraft-cli plugin test` gives each case a new design and forgets the opened file, so it cannot show
a second run. The folder of the form is tested with a copy of the package that also asks for the folder
at installation, because only a window can give the right for one run. Original code."""
import copy
import json
import os
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]


def example(name):
    return json.loads((ROOT / "format/examples" / f"{name}.pdf2sc.json").read_text(encoding="utf-8"))


class Host:
    """An installed copy of the package, in a folder of its own."""

    def __init__(self, cli, package, scratch, folder=None):
        self.cli, self.scratch, self.n = cli, scratch, 0
        plugin = scratch / "package" / "pdf2sc"
        plugin.mkdir(parents=True)
        for name in ("pdf2sc.wasm", "plugin.json"):
            (plugin / name).write_bytes((package / name).read_bytes())
        (plugin / "icons").mkdir()
        (plugin / "icons/pdf2sc.svg").write_bytes((package / "icons/pdf2sc.svg").read_bytes())
        approve = {}
        if folder:
            manifest = json.loads((plugin / "plugin.json").read_text(encoding="utf-8"))
            manifest["runtime"]["permissions"] = {"files": [{"name": "drawings", "read": True}]}
            (plugin / "plugin.json").write_text(json.dumps(manifest), encoding="utf-8")
            approve["folders"] = [{"name": "drawings", "path": str(folder), "read": True, "write": False}]
        zipped = scratch / "pdf2sc.zip"
        subprocess.run([sys.executable, "-m", "zipfile", "-c", str(zipped), str(plugin)], check=True)
        self.plugins = scratch / "plugins"
        self.plugins.mkdir()
        review = self.exec("plugin.install", {"path": str(zipped), "dry_run": True})
        self.approval = review["approval"]
        done = self.exec("plugin.install", {"path": str(zipped), "approval": self.approval,
                                            "archive": review["archive"], "approve": approve})
        assert done["installed"] is True, done

    def call(self, *args):
        self.n += 1
        settings = self.scratch / f"settings-{self.n}"
        settings.mkdir()
        return subprocess.run([self.cli, "--plugins-dir", str(self.plugins), "--keep-plugin-approvals", *args],
                              capture_output=True, text=True, check=False,
                              env=dict(os.environ, SOLIDCRAFT_SETTINGS_DIR=str(settings)))

    def exec(self, command, params):
        done = self.call("exec", command, json.dumps(params))
        assert done.returncode == 0, done.stderr
        return json.loads(done.stdout)

    def run(self, *steps):
        """(results, error) of the steps on a new design; the first error ends the run."""
        commands = []
        for name, params in steps:
            if "." not in name:
                params = {"path": str(self.plugins / "pdf2sc"), "approval": self.approval, "entry": name, "params": params}
                name = "plugin.run"
            commands.append({"command": name, "params": params})
        script = self.scratch / f"script-{self.n}.json"
        script.write_text(json.dumps({"commands": commands}), encoding="utf-8")
        done = self.call("run", str(script), "--results")
        out = json.loads(done.stdout) if done.stdout.strip() else {}
        error = None
        if isinstance(out, dict):
            error, out = json.dumps(out.get("error")) + done.stderr, out.get("results", [])
        return [r["result"] if isinstance(r, dict) and "result" in r else r for r in out], error


LIST = ("parameters.list", {"filter": "user"})
MAKE = ("make", {"panel": "pdf2sc", "event": "press", "path": "make", "row": None, "value": None})


def opened(file):
    return ("open", {"text": json.dumps(file)})


def tick(row):
    return ("tick", {"panel": "pdf2sc", "event": "edit", "path": "/sizes", "row": row, "value": None})


def rename(row, name):
    return ("rename", {"row": row, "name": name})


def by_name(listed):
    return {p["name"]: p for p in listed["parameters"]}


def row(reply, key):
    return next(r for r in reply["rows"] if r["id"] == key)


def first_run(host):
    r, error = host.run(opened(example("plate")), MAKE, LIST, ("edit.undo", {}), LIST)
    assert error is None, error
    p = by_name(r[2])
    assert {n: (x["expression"], x["value"]) for n, x in p.items()} == {
        "plate_length": ("120 mm", 120), "hole_diameter": ("9 mm", 9), "plate_thickness": ("10 mm", 10)}, p
    assert p["plate_length"]["comment"] == '[pdf2sc #5b0c9e2f7a41d836 aaaaaaaaaaaa p1: a length, named "plate length", on the drawing "120", tolerance ±0.1 mm, from cover-plate.pdf]', p
    assert "4 times" in p["hole_diameter"]["comment"]
    assert r[1]["status"].startswith("3 sizes made."), r[1]
    assert all(x["take"] != "YES" for x in r[1]["rows"])
    assert r[4]["count"] == 0, "one Undo takes all of it back"


def inches(host):
    file = example("pin-from-a-reader")
    file["drawing"]["scale"] = None  # 2.40 does not fit the marks of this example
    file["dimensions"][1].update(text="2.40", value=2.4, confirmed=True, doubtful=False)
    r, error = host.run(opened(file), MAKE, LIST)
    assert error is None, error
    got = {n: (x["expression"], x["unit"], round(x["value"], 9)) for n, x in by_name(r[2]).items()}
    assert got == {"pin_length": ("3 7/16 in", "in", 87.3125), "head_diameter": ("2.40 in", "in", 60.96),
                   "head_length": ("5/8 in", "in", 15.875)}, got


def angle(host):
    r, error = host.run(opened(example("bracket-not-finished")), MAKE, LIST)
    assert error is None, error
    got = {n: (x["expression"], x["unit"]) for n, x in by_name(r[2]).items()}
    assert got == {"angle_1": ("45 deg", "deg")}, got


def second_run(host):
    old = example("plate")
    new = copy.deepcopy(old)
    new["dimensions"][0].update(text="125", value=125)
    new["dimensions"][2]["tolerance"] = {"upper": 0.2, "lower": 0}
    del new["dimensions"][1]
    mark = "[pdf2sc #90a3f6d58e1b4c72 aaaaaaaaaaaa p1: x]"
    r, error = host.run(
        opened(old), rename("d3", "thickness"), MAKE,
        ("parameters.change", {"name": "plate_length", "new_name": "whole_length"}),
        ("parameters.change", {"name": "thickness", "comment": f"mine {mark} and mine"}),
        opened(old), opened(new), MAKE, tick("d1"), MAKE, LIST, tick("d3"), MAKE, LIST)
    assert error is None, error
    assert row(r[5], "d2")["remark"].startswith("In the design already."), r[5]
    assert row(r[5], "d1")["name"] == "whole_length", "a parameter that was renamed in the design is found again"
    first = row(r[6], "d1")
    assert (first["take"], first["design"], first["size"]) == ("no", "120 mm", "125 mm ±0.1"), first
    assert row(r[6], "gone 0")["name"] == "hole_diameter", r[6]
    assert r[7]["done"] is False, "nothing is changed that was not ticked"
    p = by_name(r[10])
    assert (p["whole_length"]["expression"], p["thickness"]["expression"], p["hole_diameter"]["expression"]) == ("125 mm", "10 mm", "9 mm"), p
    assert p["thickness"]["comment"] == f"mine {mark} and mine"
    note = by_name(r[13])["thickness"]["comment"]
    assert note.startswith("mine [pdf2sc #90a3f6d58e1b4c72 ") and "tolerance +0.2 0 mm" in note and note.endswith("] and mine"), note


def name_in_use(host):
    r, error = host.run(
        ("parameters.add", {"name": "plate_length", "expression": "50 mm"}),
        opened(example("plate")), tick("d1"), MAKE, LIST, rename("d1", "drawing_length"), tick("d1"), MAKE, LIST)
    assert error is None, error
    assert row(r[1], "d1")["take"] == "-" and "uses this name for something else" in row(r[1], "d1")["remark"], r[1]
    assert r[2]["done"] is False
    assert by_name(r[4])["plate_length"]["expression"] == "50 mm" and r[4]["count"] == 3
    assert "1 size not taken" in r[1]["status"] and "1 size not taken" in r[3]["status"], r[3]["status"]
    p = by_name(r[8])
    assert (p["plate_length"]["expression"], p["drawing_length"]["expression"]) == ("50 mm", "120 mm"), p


def changed_meanwhile(host):
    new = example("plate")
    new["dimensions"][0].update(text="125", value=125)
    r, error = host.run(opened(example("plate")), MAKE, opened(new), tick("d1"),
                        ("parameters.change", {"name": "plate_length", "expression": "121 mm"}), MAKE, LIST)
    assert error is None, error
    assert r[5]["done"] is False and "the design is different now" in r[5]["status"], r[5]
    assert by_name(r[6])["plate_length"]["expression"] == "121 mm"


def other_design(host):
    """A table is for the design that it was opened for."""
    other = host.scratch / "other.sc"
    done = host.call("exec", "--save", str(other), "parameters.add", json.dumps({"name": "mine", "expression": "1 mm"}))
    assert done.returncode == 0, done.stderr
    r, error = host.run(opened(example("plate")), ("doc.open", {"path": str(other)}), MAKE, tick("d1"), LIST)
    assert error is None, error
    assert "for another design" in r[2]["status"] and "for another design" in r[3]["status"], r
    assert list(by_name(r[4])) == ["mine"]


def the_most_sizes(host):
    """200 sizes, one call for each, stay within the calls and the work that SolidCraft allows a run."""
    file = example("plate")
    file["dimensions"] = [dict(file["dimensions"][0], id=f"d{i}", key=f"{i:016x}", name=f"step number {i}") for i in range(200)]
    r, error = host.run(opened(file), MAKE, LIST, opened(file))
    assert error is None, error
    assert r[2]["count"] == 200 and r[1]["status"].startswith("200 sizes made."), r[1]["status"]
    assert all(x["remark"] == "In the design already." for x in r[3]["rows"])


def many_parameters(host):
    """200 sizes on a design that has 800 parameters already, 200 of them from this page."""
    file = example("plate")
    file["dimensions"] = [dict(file["dimensions"][0], id=f"d{i}", key=f"{i:016x}", name=f"step number {i}") for i in range(200)]
    more = [("parameters.add", {"name": f"other_{i}", "expression": "1 mm", "comment": f"[pdf2sc #{i:016x} bbbbbbbbbbbb p1: a length, from other.pdf]"})
            for i in range(600)]
    r, error = host.run(opened(file), MAKE, *more, opened(file), LIST)
    assert error is None, error
    assert r[-1]["count"] == 800 and all(x["remark"] == "In the design already." for x in r[-2]["rows"]), r[-2]["status"]


def bad_names(host):
    for name, words in (("2nd", "does not start with a digit"), ("max", "for a unit or a function"),
                        ("a b", "only letters"), ("", "Type a name"), ("hole_diameter", "Another row")):
        _, error = host.run(opened(example("plate")), rename("d1", name))
        assert error and words in error, (name, error)


def reserved_names(host):
    """The plugin's list of names that cannot be used is SolidCraft's."""
    source = (ROOT / "plugin/src/names.rs").read_text(encoding="utf-8")
    listed = source.split("RESERVED: ")[1].split("= [")[1].split("];")[0]
    for name in [n.strip().strip('"') for n in listed.split(",") if n.strip()]:
        _, error = host.run(("parameters.add", {"name": name, "expression": "5 mm"}))
        assert error and "cannot be a parameter name" in error, (name, error)


def from_folder(cli, package, scratch):
    folder = scratch / "drawings"
    folder.mkdir(parents=True)
    text = json.dumps(example("plate"))
    (folder / "plate.pdf2sc.json").write_text(text, encoding="utf-8")
    (folder / "bom.json").write_bytes(b"\xef\xbb\xbf" + text.encode())
    (folder / "large.json").write_bytes(b" " * (2 * 1024 * 1024 + 1))
    most = 2 * 1024 * 1024
    hostile = {"deep": b"[" * most, "zeros": b"[" + b"0," * (most // 2 - 1), "binary": bytes(range(256)) * 8192}
    marks = text.replace('"points": [', '"points": [' + "[1, 2], " * 250_000, 1).encode()
    for name, data in (*hostile.items(), ("marks", marks)):
        assert len(data) <= most
        (folder / f"{name}.json").write_bytes(data)
    host = Host(cli, package, scratch, folder)
    for name in ("plate.pdf2sc.json", "plate", "bom.json"):
        r, error = host.run(("open", {"folder": str(folder), "file": name}))
        assert error is None and len(r[0]["rows"]) == 4, (name, error)
        opened_file = "plate.pdf2sc.json" if name == "plate" else name
        assert r[0]["status"].startswith(f"Opened {opened_file}, sizes from cover-plate.pdf."), r[0]["status"]
    refused = {"other.json": "There is no file", "../drawings/bom.json": "Type only the name", "": "Type the name",
               "large.json": "too large", "marks.json": "wrong number of marks",
               **{f"{n}.json": "not a file of pdf2sc" for n in hostile}}
    for name, words in refused.items():
        _, error = host.run(("open", {"folder": str(folder), "file": name}))
        assert error and words in error, (name, error)
    _, error = host.run(("open", {"folder": str(folder), "text": "x"}))
    assert error and "not both" in error, error


def main(package, scratch, cli="solidcraft-cli"):
    package, scratch = pathlib.Path(package).resolve(), pathlib.Path(scratch).resolve()
    host = Host(cli, package, scratch / "clicks")
    for test in (first_run, inches, angle, second_run, name_in_use, changed_meanwhile, other_design,
                 the_most_sizes, many_parameters, bad_names, reserved_names):
        test(host)
        print(f"{test.__name__}: ok")
    from_folder(cli, package, scratch / "folder")
    print("from_folder: ok")


if __name__ == "__main__":
    main(*sys.argv[1:])
