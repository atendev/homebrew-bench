"""Ticket 248: how often new dice change a monster's verdict, and which rule marks the ones that will.

From the repo root:
  python3 -I .plan/maps/spell-testing/assets/248-verdict-edge.py             analyse the saved runs
  python3 -I .plan/maps/spell-testing/assets/248-verdict-edge.py run BENCH   fight them again (9 min at 4 threads)
"""
import json
import math
import random
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ASSETS = Path(__file__).resolve().parent
RUNS = ASSETS / "248-verdict-edge-runs.json"
CURVE = json.loads((ASSETS.parents[3] / "data/baseline/curve.json").read_text())
SEEDS = range(1001, 1021)


def level_of(cr):
    return min(20, max(1, int(cr + 0.5)))


def fight(bench, fixture, seed):
    with tempfile.TemporaryDirectory() as out:
        cmd = ["nice", "-n", "19", bench, "batch", fixture["id"], "--seed", str(seed), "--levels", str(level_of(fixture["cr"])), "--threads", "1", "--out", out]
        for ability in fixture.get("ignored_abilities", []):
            cmd += ["--assume", f"abilities.{ability}=ignored"]
        cell = json.loads(subprocess.run(cmd, capture_output=True, text=True).stdout)["data"]["levels"][0]
    return [cell["wins"], cell["deaths"]]


def run(bench):
    jobs = [(f, s) for f in CURVE["fixtures"] for s in SEEDS]
    with ThreadPoolExecutor(4) as pool:
        cells = list(pool.map(lambda j: fight(bench, *j), jobs))
    n = len(SEEDS)
    rows = {f["id"]: {"level": level_of(f["cr"]), "cr": f["cr"], "runs": cells[i * n : (i + 1) * n]} for i, f in enumerate(CURVE["fixtures"])}
    RUNS.write_text("{\n" + ",\n".join(json.dumps(k) + ": " + json.dumps(v, separators=(",", ":")) for k, v in rows.items()) + "\n}\n")


def band(win, death):
    if win >= 0.95 and death < 0.02:
        return 0
    return 1 if win >= 0.75 and death < 0.15 else 2


def wilson(k, n, z):
    p, q = k / n, 1 + z * z / n
    mid = (p + z * z / 2 / n) / q
    half = z * math.sqrt(p * (1 - p) / n + z * z / 4 / n / n) / q
    return mid - half, mid + half


def sign(x):
    return (x > 0) - (x < 0)


def analyse():
    rows = json.loads(RUNS.read_text())
    ranks = {"low": 0, "moderate": 1, "high": 2}
    base = {(c["cr"], c["level"]): ranks[c["band"]] for c in CURVE["cells"]}

    def direction(m, wins, deaths, n=100):
        return sign(band(wins / n, deaths / n) - base[m["cr"], m["level"]])

    def kind(m, wins, deaths):
        d = direction(m, wins, deaths)
        return "no_threat" if d < 0 and wins == 100 and deaths == 0 else {0: "matches", 1: "harder", -1: "easier"}[d]

    def close(m, wins, deaths, z, n=100):
        b = base[m["cr"], m["level"]]
        (wl, wh), (dl, dh) = wilson(wins, n, z), wilson(deaths, n, z)
        return sign(band(wl, dh) - b) != sign(band(wh, dl) - b)

    ms = list(rows.values())
    pairs = [sum(kind(m, *m["runs"][a]) != kind(m, *m["runs"][a + 1]) for m in ms) for a in range(0, 20, 2)]
    turns = [sum(direction(m, *m["runs"][a]) != direction(m, *m["runs"][a + 1]) for m in ms) for a in range(0, 20, 2)]
    print("verdict changed, ten pairs", pairs, sum(pairs) / 10)
    print("direction changed         ", turns, sum(turns) / 10)

    def rule(name, marked):
        hit = [0.0, 0.0]
        miss = [0.0, 0.0]
        by = {}
        for m in ms:
            ds = [direction(m, *r) for r in m["runs"]]
            for i, r in enumerate(m["runs"]):
                change = sum(d != ds[i] for d in ds) / 19
                mark = marked(m, *r)
                side = hit if mark else miss
                side[0] += 1 / 20
                side[1] += change / 20
                seen = by.setdefault(kind(m, *r), [0.0, 0.0])
                seen[0] += mark / 20
                seen[1] += 1 / 20
        print(f"{name}: marks {hit[0]:.0f}; changes direction {hit[1] / hit[0]:.0%} marked, {miss[1] / miss[0]:.1%} unmarked; catches {hit[1] / (hit[1] + miss[1]):.0%};", {k: f"{a:.0f}/{b:.0f}" for k, (a, b) in by.items()})

    for z in (0.67, 1.0, 1.28, 1.4, 1.44, 1.645, 1.96):
        rule(f"interval z={z}", lambda m, w, d: close(m, w, d, z))
    near = lambda m, w, d: len({direction(m, w + i, d + j) for i in (-1, 0, 1) for j in (-1, 0, 1)}) > 1
    rule("within 1 fight of an edge", near)

    big = [[(sum(r[0] for r in m["runs"][a : a + 10]), sum(r[1] for r in m["runs"][a : a + 10])) for a in (0, 10)] for m in ms]
    print("direction changed between two pools of 1000 fights", sum(direction(m, *a, 1000) != direction(m, *b, 1000) for m, (a, b) in zip(ms, big)))
    marked = still = 0
    for m, pools in zip(ms, big):
        for half in (0, 1):
            if close(m, *m["runs"][10 * half], 1.28):
                marked += 0.5
                still += close(m, *pools[1 - half], 1.28, 1000) / 2
    print(f"marked at 100 fights {marked}, of those still marked at 1000 other fights {still}")

    random.seed(1)
    draw = lambda k: sum(random.random() < k / 100 for _ in range(100)) / 100
    effective = lambda cells: next((c["level"] for c in cells if band(draw(c["wins"]), draw(c["deaths"])) == 0), 21)
    gaps = [abs(effective(f["cells"]) - effective(f["cells"])) for f in CURVE["fixtures"] for _ in range(5)]
    print("effective CR changed, resampled from the curve", sum(g > 0 for g in gaps) / 5, "by more than one level", sum(g > 1 for g in gaps) / 5)


run(sys.argv[2]) if sys.argv[1:2] == ["run"] else analyse()
