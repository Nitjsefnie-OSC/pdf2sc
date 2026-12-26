"""Work on many parts that can stop and go on (#8): each finished part is one line of a file, and what stands there is not
done again. A part that fails is written down with its reason and never stops the others. Original code."""

import json
import pathlib
from concurrent.futures import ProcessPoolExecutor, as_completed
from concurrent.futures.process import BrokenProcessPool

WORKERS = 5  # each runs one program at a time
FAULT = {"state": "our fault"}  # what ended so is tried again by the next run


def lines(file):
    """{key: record} of a journal. A last line that was cut off when the run was stopped is left out."""
    out = {}
    file = pathlib.Path(file)
    if file.exists():
        for line in file.read_text(encoding="utf-8").splitlines():
            try:
                record = json.loads(line)
            except ValueError:
                continue
            out[record["key"]] = record
    return out


def work(jobs, do, file, workers=WORKERS):
    """Runs do(*args) for each {key: args} that the journal does not have yet, and returns {key: record} for all jobs."""
    file = pathlib.Path(file)
    file.parent.mkdir(parents=True, exist_ok=True)
    done = lines(file)
    open_ones = {k: a for k, a in jobs.items() if done.get(k, FAULT).get("state") == "our fault"}
    if not open_ones:
        return {k: done[k] for k in jobs}
    if file.exists() and not file.read_bytes().endswith(b"\n") and file.stat().st_size:
        with file.open("a", encoding="utf-8") as out:
            out.write("\n")
    with file.open("a", encoding="utf-8") as out, ProcessPoolExecutor(workers) as pool:
        waiting = {pool.submit(do, *args): key for key, args in open_ones.items()}
        for future in as_completed(waiting):
            key = waiting[future]
            try:
                record = future.result()
            except BrokenProcessPool:
                raise
            except Exception as error:  # a fault of ours: written down as one, never hidden
                record = {"state": "our fault", "why": type(error).__name__}
            record = {**record, "key": key}
            out.write(json.dumps(record, ensure_ascii=False) + "\n")
            out.flush()
            done[key] = record
    return {k: done[k] for k in jobs}
