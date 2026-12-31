"""Made-up sheets of a simple part with far more lines than the part has (#367), through the importer: each crowd with a few seeds.
python3 test_crowded.py <package folder> <empty folder> [solidcraft-cli]

The part has to come out whatever stands beside it or is drawn on it, right or with something to check. A view that is full of strokes is
a question, with the reason that names its lines, and in time. A hole that has no size and is drawn in another width of line is the same
question on each sheet. Original code."""

import concurrent.futures
import pathlib
import queue
import sys
import time

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[2] / "tests/sheets")]
from crowded import CROWDS, HOLES, PARTS, write  # noqa: E402
from test_styles import WORKERS, one, ready  # noqa: E402

SEEDS = 2
TOO_FULL = "No part: it has more lines than a simple part"
NO_SIZE = "No part: the size of one circle was not found"
# What the question about such a sheet says that most of its lines are.
MOST_ARE = {"too-full": "short strokes", "arcs": "most of them are rounds", "circles": "most of them are rounds"}
LONGEST = 60  # seconds for one sheet, on a computer that does other work too


def main(package, scratch, cli="solidcraft-cli"):
    start, scratch = time.monotonic(), pathlib.Path(scratch).resolve()
    jobs = [(crowd, part, seed, None) for crowd in CROWDS for part in PARTS for seed in range(SEEDS)]
    jobs += [(crowd, "cover", 0, hole) for crowd, (_, _, comes) in CROWDS.items() if comes == "part" for hole in HOLES]
    hosts = queue.SimpleQueue()
    for i in range(WORKERS):
        hosts.put(ready(cli, package, scratch / f"host-{i}"))

    def tried(job):
        path = write(scratch / "sheets", *job)
        host, began = hosts.get(), time.monotonic()
        try:
            now, why = one(host, path, True)
            seconds = time.monotonic() - began
            if job[0] in MOST_ARE and why.startswith(TOO_FULL):
                rows = host.open(path)[0]["loss_report"]["items"]
                words = next(i["message"] for i in rows if i["title"].startswith(TOO_FULL))
                if MOST_ARE[job[0]] not in words or " stand " not in words:
                    why = f"Its lines are not named: {words}"
            print(f"{' '.join(str(j) for j in job if j is not None)}: {now}, {seconds:.1f} s. {why}", flush=True)
            return now, why, seconds
        finally:
            hosts.put(host)

    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        results = dict(zip(jobs, pool.map(tried, jobs)))
    wrong = []
    for (crowd, part, seed, hole), (now, why, seconds) in results.items():
        name = f"{crowd} {part} --seed {seed}" + (f" --hole {hole}" if hole else "")
        comes, asks = ("question", NO_SIZE) if hole else (CROWDS[crowd][2], TOO_FULL)
        if comes == "part" and now not in ("right", "marked") or comes == "question" and not (now in ("question", "asked") and why.startswith(asks)):
            wrong.append(f"{name}: {now}, and it has to be a {comes}. {why}")
        if seconds > LONGEST:
            wrong.append(f"{name}: {seconds:.0f} seconds")
    print(f"\n{len(results)} sheets in {time.monotonic() - start:.0f} s", flush=True)
    sys.exit("\n".join(["", *wrong, "", "To make a sheet again: python3 -I tests/sheets/crowded.py <crowd> <part> --seed <seed>"]) if wrong else 0)


if __name__ == "__main__":
    main(*sys.argv[1:])
