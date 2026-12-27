"""Gets solidcraft-cli for Windows or macOS from its official release: python3 -I solidcraft_cli.py <empty folder>

The sums are those of SHA256SUMS.txt of that release; a file with another sum is not unpacked. In GitHub Actions the folder of
the program is added to PATH. For Linux there is install-tools.sh. Original code."""

import hashlib
import os
import pathlib
import platform
import sys
import zipfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[2] / "scripts"))
from download import download  # noqa: E402

VERSION = "0.75.0"
RELEASE = f"https://github.com/tangency-labs/solidcraft/releases/download/v{VERSION}"
FILES = {
    ("Darwin", "arm64"): ("macos-aarch64", "372a757c1820ee5f25e62ba7edc26ddb6beaa82222386211b4da08a6ac3c3d0a"),
    ("Darwin", "x86_64"): ("macos-x86_64", "b4c3a4253bbcd1c189eba52f3453912a35430f4805dbe242c9eb6f971efe54e8"),
    ("Windows", "AMD64"): ("windows-x64", "2c2d4de4c496034e288a0de3e1d5b72496c5ba612a71d40c9786230e66ba7554"),
}


def main(folder):
    system = platform.system(), platform.machine()
    if system not in FILES:
        sys.exit(f"no solidcraft-cli is named here for {' '.join(system)}")
    name, checksum = FILES[system]
    data = download(f"{RELEASE}/solidcraft-cli-{VERSION}-{name}.zip")
    if hashlib.sha256(data).hexdigest() != checksum:
        sys.exit(f"solidcraft-cli-{VERSION}-{name}.zip has not the sum of the release")
    folder = pathlib.Path(folder).resolve()
    folder.mkdir(parents=True, exist_ok=True)
    packed = folder / "cli.zip"
    packed.write_bytes(data)
    with zipfile.ZipFile(packed) as file:
        file.extractall(folder)
    packed.unlink()
    wanted = "solidcraft-cli.exe" if system[0] == "Windows" else "solidcraft-cli"
    found = [f for f in folder.rglob(wanted) if f.is_file()]
    if len(found) != 1:
        sys.exit(f"{len(found)} files have the name {wanted} in the release for {name}")
    found[0].chmod(0o755)
    if os.environ.get("GITHUB_PATH"):
        with open(os.environ["GITHUB_PATH"], "a", encoding="utf-8") as paths:
            paths.write(f"{found[0].parent}\n")
    print(found[0])


if __name__ == "__main__":
    main(*sys.argv[1:])
