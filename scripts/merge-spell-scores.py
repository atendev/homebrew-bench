#!/usr/bin/env python3
"""Merge agent scores into the spell priority tier list.

    python3 -I scripts/merge-spell-scores.py --scores DIR [DIR ...] [--out-dir DIR]

Each DIR is one scoring pass and holds scores-<n>.json files, each a list of
{id, importance, test_value, engine_cost, confidence, note}. With several DIRs,
the scores are averaged and a spell whose passes differ by 25 or more on any
scale is flagged. Run scripts/rank-spells.py first: this reads its features file.
"""
import argparse
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
W_IMPORTANCE, W_TEST, W_CHEAP = 0.5, 0.3, 0.2
TIER_CUTS = [("A", 0.15), ("B", 0.40), ("C", 0.75), ("D", 1.01)]
ORDER = "ABCD"


def tier_of(rank, n):
    pos = rank / n
    return next(t for t, c in TIER_CUTS if pos < c)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--scores", required=True, nargs="+")
    ap.add_argument("--out-dir", default=str(ROOT / ".plan/maps/spell-testing/assets"))
    args = ap.parse_args()
    out = Path(args.out_dir)

    feats = json.loads((out / "spell-priority-features.json").read_text())
    by_id = {f["id"]: f for f in feats}
    passes = []
    for d in args.scores:
        one = {}
        for p in sorted(Path(d).glob("scores-*.json")):
            for row in json.loads(p.read_text()):
                one[row["id"]] = row
        passes.append(one)
    missing = sorted(set(by_id) - set.intersection(*[set(p) for p in passes]))
    extra = sorted(set.union(*[set(p) for p in passes]) - set(by_id))
    if missing or extra:
        raise SystemExit(f"missing scores: {missing}\nunknown ids: {extra}")

    rows = []
    for f in feats:
        got = [p[f["id"]] for p in passes]
        s = {k: round(sum(g[k] for g in got) / len(got)) for k in ("importance", "test_value", "engine_cost", "confidence")}
        s["note"] = got[0]["note"]
        spread = max(max(g[k] for g in got) - min(g[k] for g in got) for k in ("importance", "test_value", "engine_cost"))
        final = (W_IMPORTANCE * s["importance"] + W_TEST * s["test_value"]
                 + W_CHEAP * (100 - s["engine_cost"]))
        rows.append({**f, **s, "spread": spread, "final": round(final, 1)})
    rows.sort(key=lambda r: (-r["final"], r["level"], r["id"]))
    for i, r in enumerate(rows):
        r["final_tier"] = tier_of(i, len(rows))
        r["flags"] = []
        if r["confidence"] < 50:
            r["flags"].append("low confidence")
        if r["spread"] >= 25:
            r["flags"].append("passes differ")
        if abs(ORDER.index(r["final_tier"]) - ORDER.index(r["tier"])) >= 2:
            r["flags"].append(f"heuristic tier {r['tier']}")

    (out / "spell-priority-scored.json").write_text(json.dumps(rows, indent=1) + "\n")

    lines = ["# Unmodeled SRD spells by modeling priority", "",
             f"{len(rows)} SRD spells have no effects entry. {len(passes)} agent pass(es) scored each from its SRD text, "
             "averaged, on three scales, "
             "0 to 100: `importance` (changes who wins, cast often), `test_value` (improves the same-level comparison "
             "for homebrew spells) and `engine_cost` (how hard to model). Final score = "
             f"{W_IMPORTANCE} x importance + {W_TEST} x test value + {W_CHEAP} x (100 - engine cost). "
             "Tiers cut the ranking at the top 15%, 40%, 75%.", "",
             "A flag marks a row to check: low agent confidence (under 50), two passes that differ by 25 or more on a scale, "
             "or the keyword heuristic from `scripts/rank-spells.py` putting it two or more tiers away.", ""]
    for t in ORDER:
        part = [r for r in rows if r["final_tier"] == t]
        lines += [f"## Tier {t} ({len(part)})", "",
                  "| Spell | Lv | Final | Imp | Test | Cost | Conf | Note | Flags |",
                  "|---|--:|--:|--:|--:|--:|--:|---|---|"]
        for r in part:
            lines.append(f"| {r['name']} | {r['level']} | {r['final']} | {r['importance']} | {r['test_value']} | "
                         f"{r['engine_cost']} | {r['confidence']} | {r['note']} | {'; '.join(r['flags'])} |")
        lines.append("")
    (out / "spell-priority.md").write_text("\n".join(lines))
    counts = {t: sum(1 for r in rows if r["final_tier"] == t) for t in ORDER}
    flagged = sum(1 for r in rows if r["flags"])
    print(f"merged {len(rows)} spells; tiers {counts}; {flagged} flagged")


if __name__ == "__main__":
    main()
