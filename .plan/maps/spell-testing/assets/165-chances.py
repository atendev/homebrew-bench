"""Chance to pass the Investigation check and to fail the Intelligence save, over the monster fixtures.
Run from the repo root: python3 -I .plan/maps/spell-testing/assets/165-chances.py"""
import glob, json

rows = []
for path in glob.glob("data/fixtures/*.json"):
    block = json.load(open(path))
    raw = (block["ability_scores"]["intelligence"] - 10) // 2
    skills = {k.lower(): v for k, v in (block.get("skills") or {}).items()}
    saves = block.get("saving_throws") or {}
    save = next((v for k, v in saves.items() if k.lower().startswith("int")), raw)
    rows.append((skills.get("investigation", raw), save))

success = lambda bonus, dc: min(20, max(0, 21 - dc + bonus)) / 20
for dc in (13, 15, 17):
    check = [success(c, dc) for c, _ in rows]
    fail = [1 - success(s, dc) for _, s in rows]
    print(f"DC {dc}: {len(rows)} fixtures, check {sum(check)/len(rows):.3f}, highest {max(check):.2f}, zero {check.count(0)}, save fails {sum(fail)/len(rows):.3f}")
