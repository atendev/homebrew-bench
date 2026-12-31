"""Probe for ticket 262: Charmed with and without its attack ban, and with and without ending on damage.
Build bench with 262-probe.patch applied; the PROBE_CHARM variable turns the ban on.
Usage: python3 -I 262-probe.py <bench binary> <output folder> [fights]"""
import json, os, pathlib, subprocess, sys

bench, out = sys.argv[1], pathlib.Path(sys.argv[2])
fights = sys.argv[3] if len(sys.argv) > 3 else "100"
out.mkdir(parents=True, exist_ok=True)
pct = lambda x: f"{100 * x['mean']:+.1f} [{100 * x['low']:+.1f}, {100 * x['high']:+.1f}]"
print("| Level | Ban | Ends on damage | Party level | Win lift | Single | Group | Casualties | Casts |\n|---|---|---|---|---|---|---|---|---|")
for level in (1, 4):
    for ends in (False, True):
        for ban in (False, True):
            sid = f"charm-{level}-{'ends' if ends else 'lasts'}-{'ban' if ban else 'today'}"
            charmed = {"condition": "charmed", "duration": {"hours": 1}, "source_ability": sid} | ({"ends_on_damage": True} if ends else {})
            entry = {"id": sid, "name": sid, "casting_time": "action", "concentration": False, "source": "homebrew", "level": level,
                     "pasted_source": f"Probe {sid}.", "target_count": 1,
                     "scaling": [{"effect_index": 0, "per_slot": {"extra_targets": {"count": 1}}}],
                     "effects": [{"saving_throw": {"ability": "wis", "dc": 0, "damage": [], "half_on_success": False,
                                                   "no_damage_on_success": False, "on_failure": [{"condition": charmed}]}}]}
            path = out / f"{sid}.json"
            path.write_text(json.dumps(entry, indent=1))
            env = {k: v for k, v in os.environ.items() if k != "PROBE_CHARM"} | ({"PROBE_CHARM": "1"} if ban else {})
            run = subprocess.run(["nice", "-n", "19", bench, "batch", "--test-spell", sid, "--spell", path, "--fights", fights, "--out", out / sid],
                                 capture_output=True, text=True, env=env)
            try:
                rows = json.loads(run.stdout)["data"]["rows"]
            except (ValueError, KeyError, TypeError):
                print(f"| {sid} | failed: {(run.stdout or run.stderr)[:500]} |", flush=True)
                continue
            for r in rows:
                head = f"| {level} | {'yes' if ban else 'no'} | {'yes' if ends else 'no'} | {r.get('party_level')} "
                if not r.get("win_lift"):
                    print(f"{head}| {r.get('status')} {r.get('reason', '')} |", flush=True)
                    continue
                print(f"{head}| {pct(r['win_lift'])} | {pct(r['single_lift'])} | {pct(r['group_lift'])} | {pct(r['casualty_change'])} | {r['casts']} |", flush=True)
