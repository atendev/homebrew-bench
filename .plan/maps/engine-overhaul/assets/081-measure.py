# usage: measure.py <repo worktree> <src copy> <log> <phase>...
import os, resource, subprocess, sys, time, fcntl
repo, src, logp = sys.argv[1:4]
lock = os.path.join(subprocess.check_output(["git", "-C", repo, "rev-parse", "--path-format=absolute", "--git-common-dir"], text=True).strip(), "heavy-job.lock")
os.chdir(src)

def log(s):
    with open(logp, "a") as f:
        f.write(s + "\n")

def others():
    out = subprocess.run(["ps", "-eo", "pcpu=,comm="], capture_output=True, text=True).stdout.split("\n")
    busy = [l.split(None, 1) for l in out if l.strip()]
    return ",".join(f"{c}:{p}" for p, c in busy if float(p) >= 40 and c != "ps") or "none"

def step(label, args, out=None):
    with open(lock, "w") as lf:
        fcntl.flock(lf, fcntl.LOCK_EX)
        load, before_o = os.getloadavg()[0], others()
        r0 = resource.getrusage(resource.RUSAGE_CHILDREN)
        t = time.monotonic()
        p = subprocess.run(["nice", "-n", "19"] + args, capture_output=True, text=True)
        wall = time.monotonic() - t
        r1 = resource.getrusage(resource.RUSAGE_CHILDREN)
        log(f"{label} rc={p.returncode} wall={wall:.1f}s user={r1.ru_utime-r0.ru_utime:.1f}s sys={r1.ru_stime-r0.ru_stime:.1f}s load={load:.1f} busy={before_o}")
    if out:
        open(out, "w").write(p.stdout + p.stderr)
    return p

def edit(path, old, new):
    s = open(path).read()
    assert s.count(old) >= 1, (path, old)
    open(path, "w").write(s.replace(old, new, 1))

ENGINE, POLICY, TURN = "bench-core/src/engine.rs", "bench-core/src/tactics/value.rs", "bench-core/src/engine/turn.rs"
pristine = {p: open(p).read() for p in (ENGINE, POLICY, TURN)}

def restore():
    for p, s in pristine.items():
        if open(p).read() != s:
            open(p, "w").write(s)

def probe(n):
    open(ENGINE, "a").write(f"#[allow(dead_code)]\nfn timing_probe_{n}() -> u32 {{ {n} }}\n")

REL = ["cargo", "build", "--release"]
FAST = ["cargo", "build", "--profile", "fast", "-p", "bench"]
TNR = ["cargo", "test", "--no-run"]
RUN = ["cargo", "test", "--no-fail-fast"]

def builds():
    step("release_clean", REL); step("release_noop", REL)
    probe(1); step("release_edit", REL); restore(); step("release_restore", REL)
    step("fast_clean", FAST)
    for n in (2, 3):
        probe(n); step(f"fast_probe{n}", FAST); restore(); step("fast_restore", FAST)
    step("test_clean", TNR); step("test_noop", TNR)
    for n in (4, 5, 6):
        probe(n); step(f"test_probe{n}", TNR); restore(); step("test_restore", TNR)

def bodies():
    step("warm_fast", FAST); step("warm_test", TNR)
    for r in (1, 2, 3):
        for name, path, old, new in (("policy", POLICY, "half_on_success { 0.5 }", f"half_on_success {{ 0.4{r} }}"),
                                     ("engine", TURN, "death_saves.successes >= 3", f"death_saves.successes >= {15 + r}")):
            for prof, cmd in (("test", TNR), ("fast", FAST)):
                edit(path, old, new); step(f"{prof}_body_{name}{r}", cmd)
                restore(); step(f"{prof}_body_{name}{r}_restore", cmd)

def tests():
    step("test_warm", TNR)
    step("test_full1", RUN, "../test_full.out"); step("test_full2", RUN)
    probe(7); step("edit_to_green", RUN); restore(); step("restore_green", RUN)
    step("test_full3", RUN)

def passes():
    b = os.path.abspath("target/release/bench")
    step("release_build", REL)
    for where, base in (("disk", os.path.abspath("..")), ("shm", "/dev/shm")):
        for r in (1, 2):
            for name, cmd in (("curve", ["generate"]), ("panel", ["panel"]), ("spells", ["generate", "--spells"])):
                out = f"{base}/w81-{name}{r}.json"
                for f in (out,):
                    if os.path.exists(f): os.remove(f)
                step(f"{name}_{where}{r}", [b, "baseline"] + cmd + ["--out", out, "--fights", "1", "--threads", "1"])
                if where == "shm": os.remove(out)

def status(label):
    import json
    d = json.loads(subprocess.run(["target/release/bench", "baseline", "status", "--spells"], capture_output=True, text=True).stdout)["data"]
    sp = d.get("spell_baseline") or {}
    log(f"{label} status curve={d['rows']} panel_current={d['spell_panel']['current']} {d['spell_panel']['reasons'][:2]} spells={sp.get('rows')} {str(sp.get('reasons'))[:220]}")

def dry(label):
    for name, cmd in (("generate", ["generate"]), ("panel", ["panel"]), ("spells", ["generate", "--spells"])):
        p = subprocess.run(["target/release/bench", "baseline"] + cmd + ["--dry-run"], capture_output=True, text=True)
        open(f"../dry_{label}_{name}.out", "w").write(p.stdout)
        import json
        d = json.loads(p.stdout)["data"]
        log(f"{label} dry {name} " + str({k: v for k, v in d.items() if not isinstance(v, (list, dict))}))

def inc():
    b = os.path.abspath("target/release/bench")
    step("A_build_base", REL); status("base")
    step("verify_sample40", [b, "baseline", "verify", "--sample", "40", "--threads", "4"], "../verify40.out")
    cargo = open("Cargo.toml").read()
    edit("Cargo.toml", 'version = "0.1.89"', 'version = "0.1.90"')
    step("A_build", REL); status("A"); dry("A")
    open("Cargo.toml", "w").write(cargo)
    E = "data/spells/effects.json"
    spells = lambda: [b, "baseline", "generate", "--spells", "--threads", "4"]
    for case, anchor in (("B", "Affects creatures of the caster's choice"), ("C", "The target is also sent to a harmless demiplane")):
        edit(E, anchor, "Timing probe. " + anchor)
        step(f"{case}_build", REL); status(case); step(f"{case}_regen_spells", spells(), f"../regen_{case}.out"); status(case + "_after")
    edit(E, '"name": "Bane",', '"name": "Bane probe",')
    step("D_build", REL); status("D"); step("D_regen_spells", spells(), "../regen_D.out"); status("D_after")
    edit("data/fixtures/spider.json", '"average": 1,', '"average": 2,')
    step("E_build", REL); status("E")
    step("E_regen_generate", [b, "baseline", "generate", "--threads", "4"], "../regen_E1.out"); status("E_mid")
    step("E_regen_panel", [b, "baseline", "panel", "--threads", "4"], "../regen_E2.out"); status("E_after")

restore()
for ph in sys.argv[4:]:
    log(f"## {ph} {time.strftime('%H:%M:%S')}")
    globals()[ph]()
    restore()
log("ALLDONE")
