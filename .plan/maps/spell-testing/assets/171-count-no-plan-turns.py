"""Counts batch turns whose Action has no legal plan, and which of them could Dodge.

Runs every fixture at levels 3, 8 and 14, one fight each. Fixtures that need an `--assume` are
refused and skipped.

Usage: python3 -I 171-count-no-plan-turns.py <bench binary> <scratch folder>
"""
import collections
import glob
import json
import re
import subprocess
import sys

BENCH, SCRATCH = sys.argv[1:3]
CANT_ACT = r"(incapacitated|stunned|paralyzed|unconscious|petrified)"
counts, able, fixtures = collections.Counter(), [], set()
for path in sorted(glob.glob("data/fixtures/*.json")):
    fixture = path.split("/")[-1][:-5]
    for level in (3, 8, 14):
        args = [BENCH, "batch", fixture, "--seed", "7", "--fight", str((level - 1) * 100 + 1), "--threads", "1", "--out", SCRATCH]
        run = subprocess.run(["nice", "-n", "19", *args], capture_output=True, text=True)
        if run.returncode != 0:
            counts["refused fights"] += 1
            continue
        data = json.loads(run.stdout)["data"]
        fixtures.add(fixture)
        counts["fights"] += 1
        counts[f"fights at level {data['level']}"] += 1
        held = collections.defaultdict(set)
        for line in data["log"].split("\n"):
            if gained := re.match(rf"\s*(.+?) is {CANT_ACT}\b", line):
                held[gained[1].lower().replace(" ", "-")].add(gained[2])
            if lost := re.search(rf"^\s*(.+?) (?:loses|is no longer) {CANT_ACT}\b", line):
                held[lost[1].lower().replace(" ", "-")].discard(lost[2])
            if decision := re.search(r"DECISION (\S+) action: (.*)", line):
                counts["Action decisions"] += 1
                if "no legal plan" in decision[2]:
                    if held[decision[1]]:
                        counts["no plan, can't act: " + "/".join(sorted(held[decision[1]]))] += 1
                    else:
                        counts["no plan, able to act"] += 1
                        able.append(f"{fixture} L{level}: {decision[1]}: {decision[2][:170]}")
print(len(fixtures), "fixtures")
for name, count in counts.most_common():
    print(count, name)
print(*able, sep="\n")
