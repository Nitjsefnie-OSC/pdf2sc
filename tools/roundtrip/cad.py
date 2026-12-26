"""Runs command scripts in solidcraft-cli, without the app: each in a fresh process, with a time limit and at low
priority. From the program's own help (solidcraft-cli --help, 0.68.0). Original code."""

import json
import pathlib
import subprocess
import tempfile

SECONDS = 180


class CadError(Exception):
    """SolidCraft refused a step or did not finish. `step` is its index in the script, or None."""

    def __init__(self, text, step=None):
        super().__init__(text)
        self.step = step


def run(commands, start=None, save=None, seconds=SECONDS):
    """The replies of these [(command, params)], on an empty design or on the file `start`."""
    script = [{"command": c, "params": p} for c, p in commands]
    with tempfile.TemporaryDirectory(prefix="roundtrip-") as folder:
        folder = pathlib.Path(folder)
        (folder / "script.json").write_text(json.dumps(script), encoding="utf-8")
        args = ["nice", "solidcraft-cli", "run", str(folder / "script.json"), "--results", "--json-out", str(folder / "out.json")]
        args += ["--in", str(start)] if start else []
        args += ["--save", str(save)] if save else []
        try:
            done = subprocess.run(args, capture_output=True, text=True, timeout=seconds)
        except subprocess.TimeoutExpired as late:
            raise CadError(f"no result after {seconds} s") from late
        out = folder / "out.json"
        reply = json.loads(out.read_text(encoding="utf-8")) if out.exists() else {}
        if isinstance(reply, dict) and "error" in reply:
            raise CadError(f"{reply['error'].get('command')}: {reply['error'].get('error')}", reply["error"].get("step"))
        if done.returncode or not isinstance(reply, list):
            raise CadError((done.stderr.strip() or "no reply").splitlines()[-1][:300])
        return reply
