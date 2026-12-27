"""The steps of docs/plugin.md "Install, update, remove", with the file itself and without a window:
python3 -I install.py <folder of release.py pack> <empty folder> [solidcraft-cli]

SolidCraft's window uses the same commands (its docs/plugins.md, "Installing" and "Removing"). An older version is made here
from the same file, with another number. Original code."""

import json
import os
import pathlib
import subprocess
import sys
import zipfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from release import the_zip  # noqa: E402


class SolidCraft:
    def __init__(self, cli, scratch):
        self.cli, self.scratch = cli, scratch
        for name in ("plugins", "settings"):
            (scratch / name).mkdir(parents=True)

    def ask(self, command, params):
        """(reply, None) or (None, why not)."""
        done = subprocess.run([self.cli, "--plugins-dir", str(self.scratch / "plugins"), "--keep-plugin-approvals", "exec", command,
                               json.dumps(params)], capture_output=True, text=True, check=False,
                              env=dict(os.environ, SOLIDCRAFT_SETTINGS_DIR=str(self.scratch / "settings")))
        return (json.loads(done.stdout), None) if done.returncode == 0 else (None, done.stdout + done.stderr)

    def do(self, command, params):
        reply, why = self.ask(command, params)
        assert why is None, why
        return reply

    def install(self, file, **more):
        """Looks at the file first and then installs exactly this one, as the window does."""
        seen = self.do("plugin.install", {"path": str(file), "dry_run": True})
        return seen, *self.ask("plugin.install", {"path": str(file), "approval": seen["approval"], "archive": seen["archive"],
                                                  "approve": {}, **more})

    def installed(self):
        return [(p["manifest"]["id"], p["manifest"]["version"]) for p in self.do("plugin.list", {})["plugins"]]


def older(file, out):
    with zipfile.ZipFile(file) as new, zipfile.ZipFile(out, "w") as old:
        for name in new.namelist():
            data = new.read(name)
            if name == "plugin.json":
                data = json.dumps(dict(json.loads(data), version="0.0.1")).encode()
            old.writestr(name, data)
    return out


def main(folder, scratch, cli="solidcraft-cli"):
    file, scratch = the_zip(pathlib.Path(folder).resolve()), pathlib.Path(scratch).resolve()
    version = file.stem.removeprefix("pdf2sc-")
    checked = subprocess.run([cli, "plugin", "check", str(file)], capture_output=True, text=True, check=False)
    assert checked.returncode == 0, checked.stdout + checked.stderr
    app = SolidCraft(cli, scratch)
    _, done, why = app.install(older(file, scratch / "older.zip"))
    assert why is None and done["installed"] is True, why
    assert app.installed() == [("pdf2sc", "0.0.1")], app.installed()
    _, _, why = app.install(file)
    assert why is not None and app.installed() == [("pdf2sc", "0.0.1")], "an installed plugin is replaced only when a person says so"
    seen, done, why = app.install(file, replace=True)
    assert why is None and done["installed"] is True, why
    assert app.installed() == [("pdf2sc", version)], app.installed()
    # docs/plugin.md says that the window asks for no folder and no group of commands at installation.
    asked = seen["permissions"]  # has to be in the reply: a field with another name would prove nothing
    assert not any(asked.values() if isinstance(asked, dict) else asked), asked
    for name in ("LICENSE", "THIRD-PARTY.txt"):
        assert (scratch / "plugins/pdf2sc" / name).is_file(), f"{name} is not installed"
    app.do("plugin.remove", {"id": "pdf2sc"})
    assert app.installed() == [] and not (scratch / "plugins/pdf2sc").exists()
    print(f"install: {file.name} installs, replaces an older version, asks for no right, and is removed again")


if __name__ == "__main__":
    main(*sys.argv[1:])
