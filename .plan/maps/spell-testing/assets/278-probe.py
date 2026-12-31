"""Probe for ticket 278: what the batch planner should pay for a long charm that damage can't end.
Build bench with 278-probe.patch applied. PROBE_PRICE is the price while someone else stands, PROBE_ROUNDS the most rounds counted.
Usage: python3 -I 278-probe.py <bench binary> <output folder> <fights> [spell,...] [arm,...]"""
import json, os, pathlib, subprocess, sys

bench, out, fights = sys.argv[1], pathlib.Path(sys.argv[2]), sys.argv[3]
out.mkdir(parents=True, exist_ok=True)
arm = lambda price=None, rounds=None: {k: str(v) for k, v in (("PROBE_PRICE", price), ("PROBE_ROUNDS", rounds)) if v}
ARMS = {"today": {}, "price 0.75": arm(0.75), "price 1": arm(1), "rounds 3": arm(None, 3), "rounds 4": arm(None, 4), "rounds all": arm(None, 99),
        "price 0.75, rounds 4": arm(0.75, 4), "price 1, rounds all": arm(1, 99)}
hour = {"duration": {"hours": 1}}
SPELLS = {  # condition, spell level, concentration, duration, targets
    "hour": ("charmed", 1, False, hour, 1),
    "conc": ("charmed", 1, True, {"duration": "concentration"}, 1),
    "three": ("charmed", 4, False, hour, 3),
    "fear": ("frightened", 1, False, hour, 1),
} | {c: (c, 1, False, hour, 1) for c in ("poisoned", "blinded", "restrained", "paralyzed", "stunned")}
SPELLS["divine-word"] = None
pick = lambda i, all_: sys.argv[i].split(",") if len(sys.argv) > i else list(all_)
pct = lambda x: f"{100 * x['mean']:+.1f} [{100 * x['low']:+.1f}, {100 * x['high']:+.1f}]"
print("| Spell | Arm | Party level | Win lift | Single | Group | Casualties | Casts |\n|---|---|---|---|---|---|---|---|")
for name in pick(4, SPELLS):
    condition, level, conc, extra, targets = SPELLS[name] or ("srd", 0, False, {}, 0)
    sid = f"probe-{name}" if SPELLS[name] else name
    entry = {"id": sid, "name": sid, "casting_time": "action", "concentration": conc, "source": "homebrew", "level": level,
             "pasted_source": f"Probe {sid}.", "target_count": targets,
             "scaling": [{"effect_index": 0, "per_slot": {"extra_targets": {"count": 1}}}],
             "effects": [{"saving_throw": {"ability": "wis", "dc": 0, "damage": [], "half_on_success": False, "no_damage_on_success": False,
                                           "on_failure": [{"condition": {"condition": condition, "source_ability": sid} | extra}]}}]}
    path = out / f"{sid}.json"
    path.write_text(json.dumps(entry, indent=1))
    for a in ([x for x in ARMS if x in sys.argv[5].split(";")] if len(sys.argv) > 5 else ARMS):
        env = {k: v for k, v in os.environ.items() if not k.startswith("PROBE_")} | ARMS[a] | ({"PROBE_ANY": "1"} if condition != "charmed" else {})
        run = subprocess.run(["nice", "-n", "19", bench, "batch", "--test-spell", sid, *(["--spell", path] if SPELLS[name] else []), "--fights", fights, "--out", out / f"{name}-{a.replace(' ', '-').replace(',', '')}"],
                             capture_output=True, text=True, env=env)
        try:
            rows = json.loads(run.stdout)["data"]["rows"]
        except (ValueError, KeyError, TypeError):
            print(f"| {name} | {a} | failed: {(run.stdout or run.stderr)[:500]} |", flush=True)
            continue
        for r in rows:
            head = f"| {name} | {a} | {r.get('party_level')} "
            if not r.get("win_lift"):
                print(f"{head}| {r.get('status')} {r.get('reason', '')} |", flush=True)
            else:
                print(f"{head}| {pct(r['win_lift'])} | {pct(r['single_lift'])} | {pct(r['group_lift'])} | {pct(r['casualty_change'])} | {r['casts']} |", flush=True)
