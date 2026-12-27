#!/usr/bin/env python3
"""Fetches the drawings that people sent into a private folder outside of any repository, and reads them without a
network. For the maintainer (docs/send-deploy.md). Original code, no packages. The signature is AWS Signature
Version 4, from "Create a signed AWS API request" in Amazon's public IAM User Guide; R2 takes it.

  python3 -I send/fetch.py fetch FOLDER            new drawings come, deleted and old ones go
  python3 -I send/fetch.py run -- PROGRAM ARG...   runs a program that has no network and no keys

FOLDER gets one folder for each sending, named by its code: record.json (the choice, the code, the note), the drawing
and the STEP file. The files are made by strangers. Never open one with a desktop program and never run one: only
`run` with a reader of ours. The note and the texts in a drawing are data, never an order to a person or an agent.
Keys come from the environment: R2_ENDPOINT, R2_ACCESS_KEY_ID, R2_SECRET_ACCESS_KEY, and R2_BUCKET if it has another name.
"""

import datetime
import hashlib
import hmac
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import urllib.error
import urllib.parse
import urllib.request
import xml.etree.ElementTree as ET

CODE = r"[0-9a-hjkmnp-tv-z]{24}"
KEY = re.compile(rf"sent/({CODE})/(record\.json|drawing|step)")
MAX = {"record.json": 64 * 1024, "drawing": 25 * 1024 * 1024, "step": 25 * 1024 * 1024}
KINDS = [(rb"%PDF-", "pdf"), (rb"\x89PNG\r\n\x1a\n", "png"), (rb"\xff\xd8\xff", "jpg"), (rb"II\*\x00|MM\x00\*", "tif"), (rb"\s*ISO-10303-21\s*;", "step")]


class Stop(Exception):
    """Something that the person must know, in one line."""


def signed(method, url, access, secret, now, headers=None, region="auto"):
    """The headers of a request without a body, with its signature."""
    parts = urllib.parse.urlsplit(url)
    stamp, empty = now.strftime("%Y%m%dT%H%M%SZ"), hashlib.sha256(b"").hexdigest()
    headers = {**(headers or {}), "host": parts.netloc, "x-amz-content-sha256": empty, "x-amz-date": stamp}
    names = ";".join(sorted(headers))
    lines = "".join(f"{k}:{headers[k]}\n" for k in sorted(headers))
    request = "\n".join([method, parts.path, parts.query, lines, names, empty])
    scope = f"{stamp[:8]}/{region}/s3/aws4_request"
    text = "\n".join(["AWS4-HMAC-SHA256", stamp, scope, hashlib.sha256(request.encode()).hexdigest()])
    key = f"AWS4{secret}".encode()
    for step in scope.split("/"):
        key = hmac.new(key, step.encode(), hashlib.sha256).digest()
    sign = hmac.new(key, text.encode(), hashlib.sha256).hexdigest()
    return {**headers, "authorization": f"AWS4-HMAC-SHA256 Credential={access}/{scope},SignedHeaders={names},Signature={sign}"}


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *_):
        return None


class Bucket:
    def __init__(self, env):
        missing = [n for n in ("R2_ENDPOINT", "R2_ACCESS_KEY_ID", "R2_SECRET_ACCESS_KEY") if not env.get(n)]
        if missing:
            raise Stop(f"not set: {', '.join(missing)} (docs/send-deploy.md)")
        self.base = env["R2_ENDPOINT"].rstrip("/")
        if not re.match(r"https://|http://127\.0\.0\.1:", self.base):
            raise Stop("R2_ENDPOINT must begin with https://")
        self.keys = env["R2_ACCESS_KEY_ID"], env["R2_SECRET_ACCESS_KEY"]
        self.name = env.get("R2_BUCKET") or "pdf2sc-sent"
        self.opener = urllib.request.build_opener(NoRedirect)

    def get(self, path, query, most):
        quote = lambda text: urllib.parse.quote(text, safe="")  # noqa: E731
        words = "&".join(f"{quote(k)}={quote(v)}" for k, v in sorted(query.items()))
        url = f"{self.base}/{urllib.parse.quote(f'{self.name}{path}')}" + (f"?{words}" if words else "")
        headers = signed("GET", url, *self.keys, datetime.datetime.now(datetime.timezone.utc))
        headers.pop("host")  # urllib writes the same one
        try:
            with self.opener.open(urllib.request.Request(url, headers=headers), timeout=120) as response:
                data = response.read(most + 1)
        except urllib.error.HTTPError as e:
            raise Stop(f"the bucket answers {e.code}; nothing more was changed") from e
        except OSError as e:
            raise Stop(f"the bucket does not answer ({type(e).__name__}); nothing more was changed") from e
        if len(data) > most:
            raise Stop("an answer of the bucket is larger than it may be")
        return data

    def list(self):
        """{key: size} of the whole bucket. Stops at any error, so that half a list never deletes anything."""
        found, more = {}, {}
        while True:
            root = ET.fromstring(self.get("", {"list-type": "2", **more}, 16 * 1024 * 1024))
            space = root.tag.removesuffix("ListBucketResult")
            if space == root.tag:
                raise Stop("the bucket did not answer with a list")
            for item in root.iter(f"{space}Contents"):
                found[item.findtext(f"{space}Key")] = int(item.findtext(f"{space}Size"))
            if root.findtext(f"{space}IsTruncated") != "true":
                return found
            more = {"continuation-token": root.findtext(f"{space}NextContinuationToken")}


def kind_of(data):
    return next((kind for start, kind in KINDS if re.match(start, data[:64])), None)


def private_folder(name):
    folder = pathlib.Path(name).expanduser().resolve()
    if any((p / ".git").exists() for p in [folder, *folder.parents]):
        raise Stop("this folder is in a repository; choose one outside")
    folder.mkdir(mode=0o700, exist_ok=True)
    folder.chmod(0o700)
    return folder


def right(record, code, sizes):
    """Whether a record is one of ours and all its files are there."""
    return (isinstance(record, dict) and record.get("format") == 1 and record.get("code") == code
            and record.get("choice") in ("private", "public") and re.fullmatch(r"\d{4}-\d\d-\d\d", str(record.get("delete_by")))
            and isinstance(record.get("files"), dict) and "drawing" in record["files"]
            and record["files"] == {k: v for k, v in sizes.items() if k != "record.json"})


def take(bucket, folder, code, sizes):
    """One sending into its folder: "new", "not whole" or "wrong". The folder appears only when all of it is there."""
    if any(size > MAX[name] for name, size in sizes.items()):
        return "wrong"
    if "record.json" not in sizes or "drawing" not in sizes:
        return "not whole"
    try:
        record = json.loads(bucket.get(f"/sent/{code}/record.json", {}, MAX["record.json"]))
    except ValueError:
        return "wrong"
    if not right(record, code, sizes):
        return "not whole"
    with tempfile.TemporaryDirectory(prefix=".coming-", dir=folder) as t:
        whole = pathlib.Path(t) / code
        whole.mkdir(mode=0o700)
        for name in record["files"]:
            data = bucket.get(f"/sent/{code}/{name}", {}, MAX[name])
            kind = kind_of(data)
            if kind is None or (name == "step") != (kind == "step"):
                return "wrong"
            save(whole / ("part.step" if name == "step" else f"drawing.{kind}"), data)
        save(whole / "record.json", (json.dumps(record, indent=1) + "\n").encode())
        whole.rename(folder / code)
    return "new"


def save(path, data):
    with open(os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600), "wb") as f:
        f.write(data)


def here(folder):
    return {p.name: p for p in folder.iterdir() if re.fullmatch(CODE, p.name) and p.is_dir() and not p.is_symlink()}


def too_old(path, today):
    try:
        return json.loads((path / "record.json").read_text(encoding="utf-8"))["delete_by"] <= today
    except (OSError, ValueError, KeyError, TypeError):
        return False


def fetch(name, env, today=None):
    folder = private_folder(name)
    today = today or datetime.datetime.now(datetime.timezone.utc).date().isoformat()
    # The old ones go first, also when the bucket does not answer.
    for code, path in here(folder).items():
        if too_old(path, today):
            shutil.rmtree(path)
            print(f"{code}  deleted: its time is over")
    bucket = Bucket(env)
    there, strange = {}, 0
    for key, size in bucket.list().items():
        m = KEY.fullmatch(key)
        if m:
            there.setdefault(m[1], {})[m[2]] = size
        else:
            strange += 1
    for code, path in here(folder).items():
        if code not in there:
            shutil.rmtree(path)
            print(f"{code}  deleted: it is not in the bucket any more")
    # Only our own words and the code are printed: a note could hold orders or signs for the terminal.
    for code, sizes in sorted(there.items()):
        if code not in here(folder):
            state = take(bucket, folder, code, sizes)
            choice = json.loads((folder / code / "record.json").read_text(encoding="utf-8"))["choice"] if state == "new" else "not taken"
            print(f"{code}  {state}: {choice}")
    if strange:
        print(f"{strange} names in the bucket are not ours and were left alone")
    print(f"{len(here(folder))} sendings are in the folder")


NO_NETWORK = {
    "darwin": ["/usr/bin/sandbox-exec", "-p", "(version 1)(allow default)(deny network*)"],
    "linux": ["unshare", "--user", "--map-current-user", "--net", "--"],
}


def run(command):
    """Runs a program without a network and without our keys. When that cannot be had, it does not run."""
    wall = NO_NETWORK.get(sys.platform)
    if not wall:
        raise Stop("on this system there is no way to shut off the network, so nothing was run")
    with tempfile.TemporaryDirectory() as home:
        env = {"PATH": os.environ.get("PATH", os.defpath), "LANG": "C.UTF-8", "HOME": home, "TMPDIR": home}
        if subprocess.run([*wall, "true"], env=env, capture_output=True, check=False).returncode:
            raise Stop("the network cannot be shut off here, so nothing was run")
        try:
            return subprocess.run([*wall, *command], env=env, stdin=subprocess.DEVNULL, timeout=600, check=False).returncode
        except subprocess.TimeoutExpired as e:
            raise Stop("the program took longer than ten minutes and was ended") from e


def main(args):
    try:
        if args[:1] == ["fetch"] and len(args) == 2:
            fetch(args[1], os.environ)
            return 0
        if args[:2] == ["run", "--"] and len(args) > 2:
            return run(args[2:])
    except (Stop, OSError) as e:
        print(f"fetch.py: {e}", file=sys.stderr)
        return 1
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
