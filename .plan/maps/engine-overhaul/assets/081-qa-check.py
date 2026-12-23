import pathlib
import re

root = pathlib.Path(__file__).resolve().parent.parent
status = {p.name[:3]: re.search(r"^status: (\S+)", p.read_text(), re.M)[1] for p in root.glob("tickets/*.md")}
for row in re.findall(r"^\| ([QA]\d+) \|.*\| (.*) \|$", (root / "assets/merge-notes.md").read_text(), re.M):
    ids = re.findall(r"\b\d{3}\b", row[1])
    ids += [f"{n:03}" for a, b in re.findall(r"\b(\d{3}) to (\d{3})\b", row[1]) for n in range(int(a) + 1, int(b))]
    print(row[0], {i: status[i] for i in sorted(ids) if status[i] != "closed"} or "all closed", len(ids))
