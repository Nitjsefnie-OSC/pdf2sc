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
            out[("drawing", f"our program stopped: {r['why']}")] += 1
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


def tables(records):
    drawn = [r for r in records if r["state"] == "drawn"]
    seen = [r for r in drawn if r.get("read")]
    total = {k: sum(r["read"][k] for r in seen) for k in ("sizes", *(k for k, _ in READ))}
    clean = sum(r["read"]["right"] == r["read"]["sizes"] and not r["read"]["invented"] for r in seen)
    out = [f"Parts: {len(records)}. With a full drawing: {len(drawn)}. Left out: {len(records) - len(drawn)}.", "",
           "| Sizes set | " + " | ".join(name for _, name in READ) + " | Drawings read without a fault |", "|---" * (len(READ) + 2) + "|",
           f"| {total['sizes']} | " + " | ".join(str(total[k]) for k, _ in READ) + f" | {clean} of {len(seen)} |", "",
           "| Built from | Same part | Another part | Not compared | Not built | SolidCraft refused |", "|---|---|---|---|---|---|"]
    for name, pick in (("what was read", lambda r: r["built"]), ("the sizes as they were set", lambda r: r.get("ideal") or r["built"])):
        states = Counter(pick(r)["state"] for r in seen)
        out.append(f"| {name} | {states['same']} | {states['differs']} | {states['not compared']} | {states['not built']} | {states['failed']} |")
    kinds = Counter(r["built"]["kind"] for r in seen if r["built"]["state"] == "same")
    out += ["", "Same part, by kind: " + (", ".join(f"{k} {n}" for k, n in kinds.most_common()) or "none") + ".", "",
            "| Parts | Whose | Cause |", "|---|---|---|"]
    out += [f"| {n} | {whose} | {what} |" for (whose, what), n in causes(records).most_common(40)]
    return "\n".join(out)
