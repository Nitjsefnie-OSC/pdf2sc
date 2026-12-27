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

VERSION = "0.74.0"
RELEASE = f"https://github.com/tangency-labs/solidcraft/releases/download/v{VERSION}"
FILES = {
    ("Darwin", "arm64"): ("macos-aarch64", "bd7e82417c5ac42bdaf0a63391d8a3bd970e428a3519d78ada57f900726da250"),
    ("Darwin", "x86_64"): ("macos-x86_64", "84ec5847039f5e1bc5b2a94b6624d12736928e0cb107e0293443c23b91143974"),
    ("Windows", "AMD64"): ("windows-x64", "fe43710cd3de3c8280dfae94166cfacf17396b5693d1c4324643d0836af8c634"),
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
