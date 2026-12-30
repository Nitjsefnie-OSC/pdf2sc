#!/usr/bin/env python3
"""Where the minutes of the CI go (#328): the last runs of ci.yml that ran all jobs, by job and by step, from GitHub's API.
python3 tools/measure/ci_times.py [--runs 10] [--repo mkinney/pdf2sc] [--json out.json]

Needs `gh`, logged in. A run of a change of text only (it has no job `pack`) and a run that was cancelled are left out.
Prints Markdown tables: each job (wait for a runner, minutes of work), its slowest steps, and the way from push to green.
Original code."""

import argparse
import collections
import datetime
import json
import statistics
import subprocess


def gh(*args):
    done = subprocess.run(["gh", *args], capture_output=True, text=True, check=True)
    return json.loads(done.stdout)


def when(text):
    return datetime.datetime.fromisoformat(text.replace("Z", "+00:00")) if text else None


def minutes(a, b):
    return (when(b) - when(a)).total_seconds() / 60 if a and b else None


def runs(repo, most):
    """The newest runs with all jobs: (run, its jobs)."""
    found = []
    listed = gh("run", "list", "-R", repo, "--workflow", "ci.yml", "--limit", "60", "--status", "completed",
                "--json", "databaseId,conclusion,event,createdAt,headSha")
    for run in listed:
        if run["conclusion"] not in ("success", "failure") or len(found) == most:
            continue
        jobs = gh("api", f"repos/{repo}/actions/runs/{run['databaseId']}/jobs?per_page=100")["jobs"]
        if any(j["name"] == "pack" for j in jobs) and all(j["conclusion"] in ("success", "failure") for j in jobs):
            found.append((run, jobs))
    return found


def middle(values):
    values = [v for v in values if v is not None]
    return statistics.median(values) if values else float("nan")


def table(head, rows):
    out = ["| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
    out += ["| " + " | ".join(f"{c:.1f}" if isinstance(c, float) else str(c) for c in row) + " |" for row in rows]
    return "\n".join(out)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--runs", type=int, default=10)
    ap.add_argument("--repo", default="mkinney/pdf2sc")
    ap.add_argument("--json", help="keep what GitHub said in this file")
    ap.add_argument("--read", help="read that file instead of asking GitHub")
    args = ap.parse_args()
    if args.read:
        with open(args.read, encoding="utf-8") as f:
            found = [(x["run"], x["jobs"]) for x in json.load(f)]
    else:
        found = runs(args.repo, args.runs)
    if args.json:
        with open(args.json, "w", encoding="utf-8") as f:
            json.dump([{"run": r, "jobs": j} for r, j in found], f)

    by_job, by_step, whole, last = {}, {}, [], {}
    for run, jobs in found:
        first = min(when(j["created_at"]) for j in jobs)
        ends = {j["name"]: when(j["completed_at"]) for j in jobs}
        end = max(ends.values())
        whole.append((end - first).total_seconds() / 60)
        slowest = max((n for n in ends if n != "tested"), key=lambda n: ends[n])
        last[slowest] = last.get(slowest, 0) + 1
        for j in jobs:
            row = by_job.setdefault(j["name"], {"wait": [], "work": [], "end": []})
            row["wait"].append(minutes(j["created_at"], j["started_at"]))
            row["work"].append(minutes(j["started_at"], j["completed_at"]))
            row["end"].append((when(j["completed_at"]) - first).total_seconds() / 60)
            for s in j.get("steps", []):
                took = minutes(s.get("started_at"), s.get("completed_at"))
                by_step.setdefault((j["name"], s["name"]), []).append(took)

    print(f"{len(found)} runs of ci.yml with all jobs, newest first: " + ", ".join(str(r["databaseId"]) for r, _ in found))
    print(f"\nFrom the first job waiting to the last job done, minutes: middle {middle(whole):.1f}, "
          f"shortest {min(whole):.1f}, longest {max(whole):.1f}")
    print("The job that ended last, before `tested`: " + ", ".join(f"{n} {c}x" for n, c in sorted(last.items(), key=lambda x: -x[1])))
    print("\n" + table(["job", "wait for a runner", "work, middle", "work, longest", "done after push, middle"],
                       [[n, middle(r["wait"]), middle(r["work"]), max(r["work"]), middle(r["end"])]
                        for n, r in sorted(by_job.items(), key=lambda x: -middle(x[1]["end"]))]))
    steps = sorted(by_step.items(), key=lambda x: -middle(x[1]))
    print("\nSteps of 0.4 minutes or more (middle of the runs that have the step):\n")
    print(table(["job", "step", "in runs", "minutes, middle", "longest"],
                [[job, name[:90], len(v), middle(v), max(x for x in v if x is not None)] for (job, name), v in steps if middle(v) >= 0.4]))
    work = [sum(minutes(j["started_at"], j["completed_at"]) or 0 for j in jobs) for _, jobs in found]
    print(f"\nAll jobs of one run together: middle {middle(work):.1f} minutes of runner time")
    same = collections.defaultdict(list)
    for (job, name), v in by_step.items():
        if "Install" in name or "cargo build" in name or "clippy" in name.lower():
            same[name[:60]].append(f"{job} {middle(v):.1f}")
    print("\nThe same step in more than one job (minutes, middle): " + "; ".join(f"{n}: {', '.join(js)}" for n, js in same.items() if len(js) > 1))


if __name__ == "__main__":
    main()
