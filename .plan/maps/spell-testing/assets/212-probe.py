"""Probe for ticket 212: fights with and without the can't-approach rule, from one prototype binary.
The binary is built from assets/212-prototype.patch and reads PROBE_FEAR to turn the rule on.
Usage: python3 -I 212-probe.py <bench binary> <output folder> [fights] (from the repo root)"""
import json, os, pathlib, subprocess, sys

bench, out = sys.argv[1], pathlib.Path(sys.argv[2])
fights = sys.argv[3] if len(sys.argv) > 3 else "500"
out.mkdir(parents=True, exist_ok=True)
SAVE = {"until_save": {"ability": "wis"}}


def fear(source, duration, dc, held=None):
    condition = {"condition": "frightened", "duration": duration, "source_ability": source}
    if held:
        condition["while"] = held
    save = {"saving_throw": {"ability": "wis", "dc": dc, "damage": [], "half_on_success": False,
                             "no_damage_on_success": False, "on_failure": [{"condition": condition}]}}
    return {"area": {"area": {"cone": {"size": 60 if dc else 30}}, "effect": save, "origin": "self_"}}


MONSTER = ("win", "deaths", "round", "failure", "damage")
SPELL = ("win_lift", "casualty_change", "casts")


def keep(row, words):
    return json.dumps({k: v for k, v in row.items() if any(w in k for w in words)})[:420]


def run(rule, name, args):
    env = {k: v for k, v in os.environ.items() if k != "PROBE_FEAR"} | ({"PROBE_FEAR": "1"} if rule else {})
    folder = out / f"{name}-{'rule' if rule else 'today'}"
    done = subprocess.run([bench, "batch", *map(str, args), "--fights", fights, *([] if "--test-spell" in args else ["--seed", "212"]), "--out", folder],
                          capture_output=True, text=True, env=env)
    try:
        return json.loads(done.stdout)["data"]
    except (ValueError, KeyError):
        sys.exit(f"{name}: {(done.stdout or done.stderr)[:1500]}")


if __name__ == "__main__":
    for fixture, dc, level in (("hydra", 15, 5), ("tyrannosaurus-rex", 15, 5), ("stone-giant", 15, 4)):
        for label, duration in (("none", None), ("turn", "until_end_of_next_turn"), ("save", SAVE)):
            block = json.loads(pathlib.Path(f"data/fixtures/{fixture}.json").read_text())
            block["id"] = f"probe-{fixture}-{label}"
            block["name"], block["source"] = block["id"], "homebrew"
            if duration:
                block.setdefault("bonus_actions", []).append(
                    {"id": "dread", "name": "Dread", "kind": "modeled", "desc": "Probe.", "effects": [fear("dread", duration, dc)]})
            ignore = [x for k in ("actions", "bonus_actions", "traits", "reactions", "legendary_actions") for a in block.get(k, [])
                      if a.get("kind") != "modeled" for x in ("--assume", f"abilities.{a['id']}=ignored")]
            path = out / f"{block['id']}.json"
            path.write_text(json.dumps(block, indent=1))
            for rule in (False, True):
                data = run(rule, f"{fixture}-{level}-{label}", [path, "--levels", level, *ignore])
                print(fixture, f"L{level}", label, "rule " if rule else "today", keep(data["levels"][0], MONSTER), flush=True)
    LOST = [{"target": "actions", "change": "none"}]
    for sid, duration, held in (("fear-today", {"concentration": None}, None),
                                ("fear-211", {"until_save": {"ability": "wis", "concentration": True}}, LOST)):
        path = out / f"{sid}.json"
        path.write_text(json.dumps({"id": sid, "name": sid, "casting_time": "action", "concentration": True, "source": "homebrew", "level": 3,
                                    "pasted_source": "Probe.", "effects": [fear(sid, duration, 0, held)]}))
        for rule in (False, True):
            print(sid, "rule " if rule else "today", keep(run(rule, sid, ["--test-spell", sid, "--spell", path])["rows"][0], SPELL), flush=True)
    for rule in (False, True):
        print("conjure-fey", "rule " if rule else "today", keep(run(rule, "conjure-fey", ["--test-spell", "conjure-fey"])["rows"][0], SPELL), flush=True)
