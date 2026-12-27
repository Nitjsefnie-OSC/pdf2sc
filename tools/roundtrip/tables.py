"""The tables of the round trip (#8): what was drawn, read and built, and the causes of what went wrong, apart by whose
fault it was: the drawing, the reader, the builder or the comparison. Only numbers and reasons, never a part. Original code."""

from collections import Counter

READ = (("right", "Right"), ("not_joined", "Right, not joined"), ("wrong", "Wrong"), ("joined_wrongly", "Wrongly joined"), ("missed", "Missed"), ("invented", "Invented"), ("sure_but_wrong", "Wrong, yet offered as fitting"))

# Reasons of the builder that are the drawing's fault: SolidCraft drew the section, but no hatch in it.
OURS = ("a hollow without a hatched section",)


def causes(records):
    """Counter of (whose, cause) by parts. A part counts once for each cause."""
    out = Counter()
    for r in records:
        if r["state"] == "left out":
            out[("drawing", f"no full drawing: {r['why']}")] += 1
        elif r["state"] == "our fault":
            out[("our program", f"stopped: {r['why']}")] += 1
        elif not r.get("read"):
            out[("reader", "the PDF was not read")] += 1
        else:
            for what in {f"a size {cause(f)}" for f in r["read"]["faults"]}:
                out[("reader", what)] += 1
            if r["read"]["scale"] not in ("agree",):
                out[("reader", f"the scale of the title block was not taken ({r['read']['scale']})")] += 1
            made = r.get("ideal")
            if made and made["state"] == "not built":
                out[("drawing" if made["why"] in OURS else "building", f"not built: {made['why']}")] += 1
            elif made and made["state"] == "not compared":
                out[("comparison", "built, but SolidCraft could not measure the difference")] += 1
            elif made and made["state"] in ("differs", "failed"):
                out[("building", "built, but another part" if made["state"] == "differs" else f"SolidCraft refused a step: {made['why']}")] += 1
    return out


def cause(fault):
    what, text, _ = fault
    sign = "" if text is None else " (diameter)" if "Ø" in text else " (radius)" if "R" in text else " (length)"
    return {"missed": "was missed", "invented": "was invented", "not joined": "was read right, but not joined", "joined wrongly": "was joined to another line"}.get(what, f"was read with a wrong {what}") + sign


def clean(r):
    """Was every size of this sheet read right, and nothing invented?"""
    return bool(r.get("read")) and r["read"]["right"] == r["read"]["sizes"] and not r["read"]["invented"]


def same(r):
    return (r.get("built") or {}).get("state") == "same"


def share(a, b):
    return f"{a} of {b} ({100 * a / b:.1f} %)" if b else "0 of 0"


def by_family(records, families):
    """A family counts as right only when all of its parts are."""
    groups = {}
    for k, r in records.items():
        groups.setdefault(families[k], []).append(r)
    drawn = [[r for r in g if r["state"] == "drawn"] for g in groups.values()]
    drawn = [g for g in drawn if g]
    out = [f"Families: {len(groups)}, of these with a full drawing for a part: {len(drawn)}. The largest: {', '.join(str(n) for n in sorted((len(g) for g in groups.values()), reverse=True)[:5])} parts.", "",
           "| Families | All parts | Some parts | No part |", "|---|---|---|---|"]
    for name, test in (("every size read right", clean), ("the same part built from what was read", same)):
        counts = Counter("all" if all(map(test, g)) else "some" if any(map(test, g)) else "none" for g in drawn)
        out.append(f"| {name} | {counts['all']} | {counts['some']} | {counts['none']} |")
    shares = [sum(r["read"]["right"] for r in g if r.get("read")) / max(1, sum(r["read"]["sizes"] if r.get("read") else len(r["sheet"]["sizes"]) for r in g)) for g in drawn]
    return [*out, "", f"Sizes read right, each family counted once: {100 * sum(shares) / max(1, len(shares)):.1f} %."]


def tables(records, families=None, causes_too=True):
    """records: {key: record}. `causes_too` is off for the parts set aside: of those nobody looks at single results."""
    every = list(records.values())
    drawn = [r for r in every if r["state"] == "drawn"]
    seen = [r for r in drawn if r.get("read")]
    states = Counter(r["state"] for r in every)
    total = {k: sum(r["read"][k] for r in seen) for k in ("sizes", *(k for k, _ in READ))}
    # The sizes of a sheet that was not read are missed: a reader that gives up is not a better one.
    unread = [r for r in drawn if not r.get("read")]
    lost = sum(len(r["sheet"]["sizes"]) for r in unread)
    total["sizes"] += lost
    total["missed"] += lost
    out = [f"Parts: {len(every)}. With a full drawing: {len(drawn)}. Left out: {states['left out']}. Our program stopped: {states['our fault']}.", "",
           "| Sizes set | " + " | ".join(name for _, name in READ) + " | Drawings read without a fault |", "|---" * (len(READ) + 2) + "|",
           f"| {total['sizes']} | " + " | ".join(str(total[k]) for k, _ in READ) + f" | {share(sum(map(clean, seen)), len(drawn))} |", "",
           f"Sizes read right and joined: {100 * total['right'] / max(1, total['sizes']):.1f} %. Sheets that were not read: {len(unread)}, their {lost} sizes count as missed.", "",
           "| Built from | Same part | Another part | Not compared | Not built | SolidCraft refused |", "|---|---|---|---|---|---|"]
    fixed = [r for r in seen if r.get("built")]
    for name, pick in (("what was read", lambda r: r["built"]), ("the sizes as they were set", lambda r: r.get("ideal") or r["built"])):
        n = Counter(pick(r)["state"] for r in fixed)
        out.append(f"| {name} | {n['same']} | {n['differs']} | {n['not compared']} | {n['not built']} | {n['failed']} |")
    kinds = Counter(r["built"]["kind"] for r in fixed if same(r))
    out += ["", "Same part, by kind: " + (", ".join(f"{k} {n}" for k, n in kinds.most_common()) or "none") + "."]
    if families:
        out += ["", *by_family(records, families)]
    if causes_too:
        of = lambda what: len({families[k] for k, r in records.items() if what in causes([r])}) if families else "-"
        out += ["", "| Parts | Families | Whose | Cause |", "|---|---|---|---|"]
        out += [f"| {n} | {of((whose, what))} | {whose} | {what} |" for (whose, what), n in causes(every).most_common(40)]
    return "\n".join(out)
