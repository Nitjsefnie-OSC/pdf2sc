"""Made-up sheets of a simple part with far more lines than the part has (#367), through the importer: each crowd with a few seeds.
python3 test_crowded.py <package folder> <empty folder> [solidcraft-cli]

The part has to come out whatever stands beside it or is drawn on it, right or with something to check. A view that is full of strokes is
a question, with the reason that names its lines, and in time. Original code."""

import concurrent.futures
import pathlib
import queue
import sys
import time

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[2] / "tests/sheets")]
from crowded import CROWDS, PARTS, write  # noqa: E402
from test_styles import WORKERS, one, ready  # noqa: E402

SEEDS = 2
TOO_FULL = "No part: it has more lines than a simple part"
LONGEST = 60  # seconds for one sheet, on a computer that does other work too


def main(package, scratch, cli="solidcraft-cli"):
    start, scratch = time.monotonic(), pathlib.Path(scratch).resolve()
    jobs = [(crowd, part, seed) for crowd in CROWDS for part in PARTS for seed in range(SEEDS)]
    hosts = queue.SimpleQueue()
    for i in range(WORKERS):
        hosts.put(ready(cli, package, scratch / f"host-{i}"))

    def tried(job):
        path = write(scratch / "sheets", *job)
        host, began = hosts.get(), time.monotonic()
        try:
            now, why = one(host, path, True)
            seconds = time.monotonic() - began
            print(f"{' '.join(map(str, job))}: {now}, {seconds:.1f} s. {why}", flush=True)
            return now, why, seconds
        finally:
            hosts.put(host)

    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        results = dict(zip(jobs, pool.map(tried, jobs)))
    wrong = []
    for (crowd, part, seed), (now, why, seconds) in results.items():
        comes = CROWDS[crowd][2]
        if comes == "part" and now not in ("right", "marked") or comes == "question" and not (now == "question" and why.startswith(TOO_FULL)):
            wrong.append(f"{crowd} {part} --seed {seed}: {now}, and it has to be a {comes}. {why}")
        if seconds > LONGEST:
            wrong.append(f"{crowd} {part} --seed {seed}: {seconds:.0f} seconds")
    print(f"\n{len(results)} sheets in {time.monotonic() - start:.0f} s", flush=True)
    sys.exit("\n".join(["", *wrong, "", "To make a sheet again: python3 -I tests/sheets/crowded.py <crowd> <part> --seed <seed>"]) if wrong else 0)


if __name__ == "__main__":
    main(*sys.argv[1:])
