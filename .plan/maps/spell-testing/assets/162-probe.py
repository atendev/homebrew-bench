"""Probe for ticket 162: Fear and a Panicked-only Eyebite with different lost-turn shapes.
Usage: python3 -I 162-probe.py <bench binary> <output folder> [fights]"""
import json, pathlib, subprocess, sys

bench, out = sys.argv[1], pathlib.Path(sys.argv[2])
fights = sys.argv[3] if len(sys.argv) > 3 else "100"
out.mkdir(parents=True, exist_ok=True)
SAVE = {"until_save": {"ability": "wis", "concentration": True}}
LOST = [{"target": "actions", "change": "none"}]
FLEE = [{"target": {"behavior_table": {"die": 4, "rows": [{"from": 1, "to": 4, "behavior": "move_away"}]}}, "change": "none"}]
SHAPES = {
    "today": ("concentration", None),
    "one-turn": ("until_end_of_next_turn", LOST),
    "save": (SAVE, LOST),
    "save-flee": (SAVE, FLEE),
    "held": ("concentration", LOST),
}


def entry(spell, shape):
    duration, held = SHAPES[shape]
    duration = {"concentration": None} if duration == "concentration" else duration
    sid = f"{spell}-{shape}"
    condition = {"condition": "frightened", "duration": duration, "source_ability": sid}
    if held:
        condition["while"] = held
    save = {"saving_throw": {"ability": "wis", "dc": 0, "damage": [], "half_on_success": False,
                             "no_damage_on_success": False, "on_failure": [{"condition": condition}]}}
    e = {"id": sid, "name": sid, "casting_time": "action", "concentration": True, "source": "homebrew",
         "pasted_source": f"Probe of {spell}, {shape}."}
    if spell == "fear":
        return e | {"level": 3, "effects": [{"area": {"area": {"cone": {"size": 30}}, "effect": save, "origin": "self_"}}]}
    return e | {"level": 6, "target_count": 1, "repeat": "action", "effects": [save]}


pct = lambda x: f"{100 * x['mean']:+.1f} [{100 * x['low']:+.1f}, {100 * x['high']:+.1f}]"
print("| Entry | Control | Win lift | Single | Group | Casualties | Casts |\n|---|---|---|---|---|---|---|")
for spell in ("fear", "panicked"):
    for shape in SHAPES:
        if spell == "panicked" and shape.startswith("save"):
            continue
        e = entry(spell, shape)
        path = out / f"{e['id']}.json"
        path.write_text(json.dumps(e, indent=1))
        run = subprocess.run([bench, "batch", "--test-spell", e["id"], "--spell", path, "--fights", fights, "--out", out / e["id"]],
                             capture_output=True, text=True)
        try:
            rows = json.loads(run.stdout)["data"]["rows"]
        except (ValueError, KeyError, TypeError):
            print(f"| {e['id']} | failed: {(run.stdout or run.stderr)[:400]} |")
            continue
        for r in rows:
            if r.get("status", "measured") != "measured" or not r.get("win_lift"):
                print(f"| {e['id']} | {json.dumps(r)[:300]} |")
                continue
            print(f"| {e['id']} | {100 * r['control_win_rate']:.1f} | {pct(r['win_lift'])} | {pct(r['single_lift'])} | {pct(r['group_lift'])} | {pct(r['casualty_change'])} | {r['casts']} |", flush=True)
