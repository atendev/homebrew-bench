#!/usr/bin/env python3
"""Top functions of a saved profile and its .syms.json sidecar: python3 -I top.py [dir]."""
import collections, gzip, json, pathlib, re, sys

root = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else __file__).resolve()
root = root if root.is_dir() else root.parent


def short(name):
    name = re.sub(r"::<.*>$", "", name)
    return name if len(name) <= 95 else name[:92] + "..."


def tables(path):
    p = json.load(gzip.open(path))
    s = json.load(gzip.open(str(path)[:-3] + ".syms.json.gz"))
    strings = s["string_table"]
    syms = {}
    for lib in s["data"]:
        table = lib["symbol_table"]
        syms[lib["debug_name"]] = {rva: strings[table[i]["symbol"]] for rva, i in lib["known_addresses"]}
    return p, syms


for label in ("before", "after"):
    for work in ("bane", "curve"):
        p, syms = tables(root / label / f"{work}.json.gz")
        own, total, libs, n = collections.Counter(), collections.Counter(), collections.Counter(), 0
        for t in p["threads"]:
            strings = t.get("stringArray") or p["shared"]["stringArray"]
            frames, funcs, res, stacks = t["frameTable"], t["funcTable"], t["resourceTable"], t["stackTable"]

            def name(frame):
                func = frames["func"][frame]
                r = funcs["resource"][func]
                if r is None or r < 0:
                    return "?", "?"
                lib = p["libs"][res["lib"][r]]["debugName"]
                return lib, syms.get(lib, {}).get(frames["address"][frame], strings[funcs["name"][func]])

            for k in t["samples"]["stack"]:
                n += 1
                lib, leaf = name(stacks["frame"][k])
                libs[lib] += 1
                own[short(leaf)] += 1
                seen = set()
                while k is not None:
                    lib, f = name(stacks["frame"][k])
                    if lib == "bench":
                        seen.add(short(f))
                    k = stacks["prefix"][k]
                total.update(seen)
        print(f"\n### {label}, {work} ({n:,} samples)\n")
        print(", ".join(f"{lib} {c / n:.0%}" for lib, c in libs.most_common(3)))
        print("\n| Self | Function |\n|---|---|")
        for f, c in own.most_common(15):
            print(f"| {c / n:.1%} | `{f}` |")
        print("\n| With callees | Function |\n|---|---|")
        for f, c in [x for x in total.most_common() if "bench_core" in x[0]][:12]:
            print(f"| {c / n:.1%} | `{f}` |")
