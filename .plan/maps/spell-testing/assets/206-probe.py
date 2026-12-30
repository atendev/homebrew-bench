"""Probe for ticket 206: Command, Dominate and Compulsion built only from parts the engine has.
Usage: python3 -I 206-probe.py <bench binary> <output folder> [fights]"""
import json, pathlib, subprocess, sys

bench, out = sys.argv[1], pathlib.Path(sys.argv[2])
fights = sys.argv[3] if len(sys.argv) > 3 else "100"
out.mkdir(parents=True, exist_ok=True)
NEXT = "until_end_of_next_turn"
SAVE = {"until_save": {"ability": "wis", "concentration": True}}
HURT = {"until_save": {"ability": "wis", "concentration": True, "on_damage": "normal", "turn_end": False}}
STILL = {"target": "speed", "change": {"set": 0}}
LOST = {"target": "actions", "change": "none"}
NO_REACT = {"target": "reactions", "change": "none"}


def cond(name, duration, held=()):
    c = {"condition": name, "duration": duration, "source_ability": "SID"}
    return {"condition": c | ({"while": list(held)} if held else {})}


def mod(m, **more):
    return {"timed_modifier": m | {"duration": NEXT, "source_ability": "SID"} | more}


def save(landed):
    return {"saving_throw": {"ability": "wis", "dc": 0, "damage": [], "half_on_success": False,
                             "no_damage_on_success": False, "on_failure": landed}}


HALT = [mod(LOST), mod(STILL)]
def grovel(prone):
    return [mod({"target": "turn_start", "change": "none"}, on_turn_start=[cond("prone", prone)])] + HALT


GROVEL = grovel("until_start_of_next_turn")
# id: (spell level, concentration, effects landed on a failed save, area or not)
SHAPES = {
    "command-today": (1, False, [cond("prone", "instant")], False),
    "command-halt": (1, False, HALT, False),
    "command-grovel": (1, False, GROVEL, False),
    "command-grovel-long": (1, False, grovel(NEXT), False),
    "command-choice": (1, False, [{"choose_one": {"options": [{"id": "halt", "effects": HALT}, {"id": "grovel", "effects": GROVEL}]}}], False),
    "command-five": (1, False, [{"choose_one": {"options": [
        {"id": "halt", "effects": HALT}, {"id": "grovel", "effects": GROVEL}, {"id": "drop", "effects": HALT},
        {"id": "approach", "effects": [mod(LOST)]}, {"id": "flee", "effects": [mod(LOST)]}]}}], False),
    "dominate-4-today": (4, True, [cond("charmed", HURT)], False),
    "dominate-4-lost-turns": (4, True, [cond("charmed", HURT, [LOST, STILL, NO_REACT])], False),
    "dominate-5-lost-turns": (5, True, [cond("charmed", HURT, [LOST, STILL, NO_REACT])], False),
    "dominate-8-lost-turns": (8, True, [cond("charmed", HURT, [LOST, STILL, NO_REACT])], False),
    "compulsion-charm": (4, True, [cond("charmed", SAVE)], True),
    "compulsion-pinned": (4, True, [cond("charmed", SAVE, [STILL])], True),
    "compulsion-lost-turns": (4, True, [cond("charmed", SAVE, [STILL, LOST])], True),
}
pct = lambda x: f"{100 * x['mean']:+.1f} [{100 * x['low']:+.1f}, {100 * x['high']:+.1f}]"
print("| Entry | Party level | Control | Win lift | Single | Group | Casualties | Casts |\n|---|---|---|---|---|---|---|---|")
only = sys.argv[4] if len(sys.argv) > 4 else ""
for sid, (level, conc, landed, wide) in SHAPES.items():
    if only not in sid:
        continue
    effect = json.loads(json.dumps(save(landed)).replace("SID", sid))
    if wide:
        effect = {"area": {"area": {"emanation": {"radius": 30}}, "origin": "self_", "spares": "chosen", "effect": effect}}
    entry = {"id": sid, "name": sid, "casting_time": "action", "concentration": conc, "source": "homebrew", "level": level,
             "pasted_source": f"Probe {sid}.", "effects": [effect]} | ({} if wide else {"target_count": 1})
    if sid.startswith("command"):
        entry["scaling"] = [{"effect_index": 0, "per_slot": {"extra_targets": {"count": 1}}}]
    path = out / f"{sid}.json"
    path.write_text(json.dumps(entry, indent=1))
    run = subprocess.run(["nice", "-n", "19", bench, "batch", "--test-spell", sid, "--spell", path, "--fights", fights, "--out", out / sid],
                         capture_output=True, text=True)
    try:
        rows = json.loads(run.stdout)["data"]["rows"]
    except (ValueError, KeyError, TypeError):
        print(f"| {sid} | failed: {(run.stdout or run.stderr)[:500]} |", flush=True)
        continue
    for r in rows:
        if not r.get("win_lift"):
            print(f"| {sid} | {r.get('party_level')} | {r.get('status')} {r.get('reason', '')} |", flush=True)
            continue
        print(f"| {sid} | {r['party_level']} | {100 * r['control_win_rate']:.1f} | {pct(r['win_lift'])} | {pct(r['single_lift'])} | {pct(r['group_lift'])} | {pct(r['casualty_change'])} | {r['casts']} |", flush=True)
