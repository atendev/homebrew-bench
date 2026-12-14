#!/usr/bin/env python3
"""Rank the SRD spells that data/spells/effects.json does not model yet.

Reads the SRD spell file, keeps spells with no effects entry, pulls fight-relevant
facts from each description, and writes a features file and a tier list.

    python3 -I scripts/rank-spells.py [--out-dir DIR]

The score is a heuristic. It decides the order for review, not what to model.
"""
import argparse
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRD = ROOT / "data/srd/2024/5e-SRD-Spells.json"
EFFECTS = ROOT / "data/spells/effects.json"

CONDITIONS = ["blinded", "charmed", "deafened", "frightened", "grappled", "incapacitated",
              "invisible", "paralyzed", "petrified", "poisoned", "prone", "restrained",
              "stunned", "unconscious"]
BUFF = ["advantage on", "temporary hit points", "bonus to ac", "+2 bonus", "+1 bonus",
        "resistance to", "immunity to", "extra damage", "additional damage",
        "regain", "hit points equal", "speed increases", "extra action"]
NONCOMBAT = ["you learn", "message", "teleport", "divination", "scry", "sending",
             "speak with", "create food", "purify", "tiny hut", "magic mouth", "illusion of",
             "disguise", "identify", "detect", "locate", "commune", "contact", "augury",
             "rope trick", "alarm", "comprehend", "tongues", "arcane lock", "knock",
             "mending", "prestidigitation", "light", "fabricate", "wall of stone"]
AREA = re.compile(r"(\d+)-foot[- ](radius|cone|cube|line|sphere|cylinder|emanation|square)")
DICE = re.compile(r"\b\d+d\d+\b")
SAVE = re.compile(r"(strength|dexterity|constitution|intelligence|wisdom|charisma) saving throw")
TURN = re.compile(r"(at the end of|at the start of|each of) (each of )?(its|your|the target's|their) turns?")
FIGHT_CLASSES = {"bard", "cleric", "druid", "paladin", "ranger", "sorcerer", "warlock", "wizard"}


def clean(spell):
    desc = spell.get("description", "")
    if isinstance(desc, list):
        desc = " ".join(desc)
    return desc.lower()


def features(spell):
    text = clean(spell) + " " + str(spell.get("higher_level", "")).lower()
    school = spell["school"]["name"] if isinstance(spell["school"], dict) else str(spell["school"])
    classes = [c["index"] if isinstance(c, dict) else str(c) for c in spell.get("classes", [])]
    cast = str(spell.get("casting_time", "")).lower()
    return {
        "id": spell["index"],
        "name": spell["name"],
        "level": spell["level"],
        "school": school,
        "classes": classes,
        "casting_time": spell.get("casting_time"),
        "range": spell.get("range"),
        "duration": spell.get("duration"),
        "concentration": bool(spell.get("concentration")),
        "ritual": bool(spell.get("ritual")),
        "damage_dice": len(DICE.findall(text)),
        "saves": sorted(set(SAVE.findall(text))),
        "conditions": [c for c in CONDITIONS if c in text],
        "area": bool(AREA.search(text)),
        "repeat_save": bool(TURN.search(text) and SAVE.search(text)),
        "buff_phrases": [b for b in BUFF if b in text],
        "noncombat_phrases": [n for n in NONCOMBAT if n in text],
        "summons": "summon" in text or "conjure" in spell["name"].lower(),
        "needs_move": "teleport" in text or "polymorph" in text or "transform" in text,
        "quick_cast": cast in ("action", "bonus action", "reaction"),
        "text_len": len(text),
    }


def score(f, thin_levels):
    s = 0.0
    s += min(f["damage_dice"], 3) * 2.0
    s += len(f["saves"]) * 1.0
    s += min(len(f["conditions"]), 3) * 1.5
    s += 2.0 if f["area"] else 0.0
    s += 1.0 if f["concentration"] else 0.0
    s += 1.5 if f["repeat_save"] else 0.0
    s += min(len(f["buff_phrases"]), 3) * 1.0
    s += 2.0 if f["quick_cast"] else -3.0
    s -= min(len(f["noncombat_phrases"]), 3) * 1.5
    s -= 3.0 if f["ritual"] else 0.0
    s += len(set(f["classes"]) & FIGHT_CLASSES) * 0.4
    s += 1.5 if f["level"] in thin_levels else 0.0
    s += 0.5 if f["summons"] else 0.0
    return round(s, 2)


def tiers(ranked):
    n = len(ranked)
    cuts = [("A", 0.15), ("B", 0.40), ("C", 0.75), ("D", 1.01)]
    out = {}
    for i, f in enumerate(ranked):
        pos = i / n
        out[f["id"]] = next(t for t, c in cuts if pos < c)
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out-dir", default=str(ROOT / ".plan/maps/spell-testing/assets"))
    args = ap.parse_args()

    srd = json.loads(SRD.read_text())
    modeled = set(json.loads(EFFECTS.read_text()))
    todo = [s for s in srd if s["index"] not in modeled]
    by_level_total, by_level_done = {}, {}
    for s in srd:
        by_level_total[s["level"]] = by_level_total.get(s["level"], 0) + 1
        if s["index"] in modeled:
            by_level_done[s["level"]] = by_level_done.get(s["level"], 0) + 1
    thin = {lv for lv, t in by_level_total.items() if by_level_done.get(lv, 0) / t < 0.3 and lv > 0}

    feats = [features(s) for s in todo]
    for f in feats:
        f["score"] = score(f, thin)
    feats.sort(key=lambda f: (-f["score"], f["level"], f["id"]))
    tier = tiers(feats)
    for f in feats:
        f["tier"] = tier[f["id"]]

    out = Path(args.out_dir)
    out.mkdir(parents=True, exist_ok=True)
    (out / "spell-priority-features.json").write_text(json.dumps(feats, indent=1) + "\n")

    lines = ["# Unmodeled SRD spells by modeling priority", "",
             f"{len(feats)} of {len(srd)} SRD spells have no effects entry. Score is a heuristic from the SRD text "
             "(damage dice, saves, conditions, area, repeat saves, buffs, casting time, class reach), "
             "plus a bonus for levels with thin coverage. It orders the review; it is not a decision.", "",
             f"Thin levels (under 30% modeled): {sorted(thin)}", ""]
    for t in "ABCD":
        rows = [f for f in feats if f["tier"] == t]
        lines += [f"## Tier {t} ({len(rows)})", "", "| Spell | Lv | Score | Why |", "|---|--:|--:|---|"]
        for f in rows:
            why = []
            if f["damage_dice"]:
                why.append("damage")
            if f["saves"]:
                why.append("save " + "/".join(x[:3] for x in f["saves"]))
            if f["conditions"]:
                why.append(", ".join(f["conditions"][:3]))
            if f["area"]:
                why.append("area")
            if f["repeat_save"]:
                why.append("repeat save")
            if f["concentration"]:
                why.append("conc")
            if f["noncombat_phrases"]:
                why.append("utility words")
            lines.append(f"| {f['name']} | {f['level']} | {f['score']} | {'; '.join(why)} |")
        lines.append("")
    (out / "spell-priority.md").write_text("\n".join(lines))
    print(f"{len(feats)} spells ranked; wrote {out}/spell-priority.md and spell-priority-features.json")


if __name__ == "__main__":
    main()
