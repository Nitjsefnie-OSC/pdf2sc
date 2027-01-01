# 458: Quick tests on each merge, all of them once a day

**Status:** proposed in the pull request that adds this file, for [#458](https://github.com/mkinney/pdf2sc/issues/458). Recorded there before: the daily run goes on a computer of our own, which is no runner of GitHub and cannot write to GitHub ([comment](https://github.com/mkinney/pdf2sc/issues/458#issuecomment-8268624747)).

The tests grew until a job came to its limit. GitHub cuts such a job off and calls it "cancelled", which looks as if a person had stopped it: on 2026-12-31 the job `open` on `main` and the daily run were cut off, and nobody was told.

## What goes where

[tests/groups.json](../../tests/groups.json) is the one list of all groups of tests: what each one is, its command, its sheets, its measured minutes, the job that runs it on a merge, and its form once a day. `python3 scripts/groups.py list` prints it with the sums.

- **On each merge** runs what finds a fault of a kind that was there before. A group stays whole when it is short. Of a long one these sheets stay, by name, in [sharp.json](../../plugin/importer/ci/sharp.json): each that came wrong with an older version, tried with the packages from before each repair; and one of each form that the sheet maker knows.
- **Once a day** each group runs at its full size, and with new made-up sheets. The seed is the number of the day, and the same seed makes the same sheets.
- **With a pull request that changes what a long group tests** that group runs at its full size too, by the `paths` in the list ([made-up-sheets.yml](../../.github/workflows/made-up-sheets.yml)). No label: one that a person has to think of is forgotten. For all other cases there is the run by hand.
- **Nothing moves by feeling.** A group goes to the daily run, or gets a smaller form on a merge, for its measured minutes. They stand in the list, and the run shows the slowest ten.

When a fault is repaired, its sheet goes into `sharp.json` in the same pull request, when its group is not whole on a merge.

## Limits

- The groups of a job take half of its limit at most, by their measured minutes. [scripts/test_groups.py](../../scripts/test_groups.py) is red when they take more.
- Each group has a budget on a merge (`most`). When it is over, the run says so at that moment and names the group. That is a warning, because a runner can be slow.
- [groups.py](../../scripts/groups.py) ends a group three minutes before the job comes to its limit. Then the job is red, which everybody sees, and not "cancelled".

## Once a day

[scripts/daily.py](../../scripts/daily.py) is the same script on our computer and in the workflow:

```sh
python3 scripts/daily.py <folder> --cores 4 --seed 20818     # writes <folder>/result.json
python3 scripts/daily_issue.py <folder>/result.json --dry     # prints the text of the issue, or that there is nothing to tell
```

It tests the commit that is checked out, in a copy of its own, without a token. The result has each group as "green", "red" or "cut", and each red sheet with the command that makes it again. Every group is "cut" in it until it has run, so the file is true also when the computer goes off.

**Who tells it.** On our computer: whoever starts the script sends the text. For the workflows on `main`: [tell.yml](../../.github/workflows/tell.yml), when a run of CI, Pages or Made-up sheets is red or was cut off. One issue is open at a time, and each further run is a comment there. Only one small job can write, and only issues. It has no code of the repository, and names and lines of logs stand in the text as code only.

New seeds for the scanner fuzz can find a text that is read wrong. That is no fault of the commit, so the group stays green, as before; the finds stand in `result.json` under `finds`, each with the command that makes it a fixed case.

## A release

[plugin-release.yml](../../.github/workflows/plugin-release.yml) goes on only when the workflow "Made-up sheets" is green for the same commit. A person starts that run: Actions > Made-up sheets > Run workflow > Use workflow from: the tag. Or:

```sh
gh workflow run made-up-sheets.yml --ref v0.2.0
```

The run on our own computer does not count for this, because GitHub has no record of it.

## Dropped

- A time of day in the workflow: the daily run is on our computer, which has no limit of 45 minutes, and twice the same run tells nothing new.
- An issue for each red day: after a week nobody reads them.
- A smaller set by chance on each merge: the same commit has to give the same answer.
- Step sheets in the daily run. They need [build123d](415-kernel-for-tests.md), and run at full size when their files change.

## The price

A change can make a sheet worse that only the daily run has. It is found a day later, and the report names the commits since the last green run. Until our computer runs the script each day, only a run by hand finds it.

**Cost to change:** small. A group moves by its lines in the list.
