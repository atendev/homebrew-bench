"""Probe for ticket 274: what the batch planner should pay for Charmed.
Build bench with 274-probe.patch applied. PROBE_PRICE picks the price and PROBE_AVG leaves charmers out of a bearer's threat average.
Usage: python3 -I 274-probe.py <bench binary> <output folder> <fights> [spell,...] [arm,...]"""
import json, os, pathlib, subprocess, sys

bench, out, fights = sys.argv[1], pathlib.Path(sys.argv[2]), sys.argv[3]
out.mkdir(parents=True, exist_ok=True)
ARMS = {"today": {}, "today-avg": {"PROBE_AVG": "1"}} | {
    a: {"PROBE_PRICE": a, "PROBE_AVG": "1"} for a in ("flat:0", "flat:0.25", "last:0", "last:0.25", "last:0.5", "last:0.75", "last:1", "drop", "q:0.5")} | {
    f"{a}-lone": {"PROBE_PRICE": a, "PROBE_AVG": "1", "PROBE_LONE": "1"} for a in ("last:0", "q:0.5")}
hour = {"duration": {"hours": 1}}
SPELLS = {
    "ends-1": (1, False, hour | {"ends_on_damage": True}, 1),
    "ends-4": (4, False, hour | {"ends_on_damage": True}, 1),
    "lasts-1": (1, False, hour, 1),
    "lasts-4": (4, False, hour, 1),
    "compulsion": (4, True, {"duration": {"until_save": {"ability": "wis", "concentration": True}}}, 3),
    "irresistible-dance": None,
    "dominate-person": None,
    "dominate-monster": None,
}
pick = lambda i, all_: sys.argv[i].split(",") if len(sys.argv) > i else list(all_)
pct = lambda x: f"{100 * x['mean']:+.1f} [{100 * x['low']:+.1f}, {100 * x['high']:+.1f}]"
print("| Spell | Price | Party level | Win lift | Single | Group | Casualties | Casts |\n|---|---|---|---|---|---|---|---|")
for name in pick(4, SPELLS):
    args = ["--test-spell", name]
    if SPELLS[name]:
        level, conc, extra, targets = SPELLS[name]
        sid = f"probe-{name}"
        entry = {"id": sid, "name": sid, "casting_time": "action", "concentration": conc, "source": "homebrew", "level": level,
                 "pasted_source": f"Probe {sid}.", "target_count": targets,
                 "scaling": [{"effect_index": 0, "per_slot": {"extra_targets": {"count": 1}}}],
                 "effects": [{"saving_throw": {"ability": "wis", "dc": 0, "damage": [], "half_on_success": False, "no_damage_on_success": False,
                                               "on_failure": [{"condition": {"condition": "charmed", "source_ability": sid} | extra}]}}]}
        path = out / f"{sid}.json"
        path.write_text(json.dumps(entry, indent=1))
        args = ["--test-spell", sid, "--spell", path]
    for arm in pick(5, ARMS):
        env = {k: v for k, v in os.environ.items() if not k.startswith("PROBE_")} | ARMS[arm]
        run = subprocess.run(["nice", "-n", "19", bench, "batch", *args, "--fights", fights, "--out", out / f"{name}-{arm.replace(':', '-')}"],
                             capture_output=True, text=True, env=env)
        try:
            rows = json.loads(run.stdout)["data"]["rows"]
        except (ValueError, KeyError, TypeError):
            print(f"| {name} | {arm} | failed: {(run.stdout or run.stderr)[:500]} |", flush=True)
            continue
        for r in rows:
            head = f"| {name} | {arm} | {r.get('party_level')} "
            if not r.get("win_lift"):
                print(f"{head}| {r.get('status')} {r.get('reason', '')} |", flush=True)
            else:
                print(f"{head}| {pct(r['win_lift'])} | {pct(r['single_lift'])} | {pct(r['group_lift'])} | {pct(r['casualty_change'])} | {r['casts']} |", flush=True)
