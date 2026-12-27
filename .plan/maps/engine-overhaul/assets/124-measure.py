import fcntl, os, re, shutil, subprocess, sys, time, resource
W = "/home/aten/.t3/worktrees/homebrew-bench/t3-525b3705-d168aa4e662aabeb"
S = os.path.dirname(os.path.abspath(__file__))
LOG = S + "/raw.log"
LOCK = subprocess.check_output(["git", "-C", W, "rev-parse", "--path-format=absolute", "--git-common-dir"], text=True).strip() + "/heavy-job.lock"
FILES = ["bench-core/src/tactics/value.rs", "bench-core/src/engine/turn.rs"]

def log(s):
    with open(LOG, "a") as f:
        f.write(s + "\n")

def others():
    out = subprocess.check_output(["ps", "-eo", "stat=,args="], text=True)
    return [l for l in out.splitlines() if not l.startswith("Z")
            and re.search(r"(^\S+\s+(\S*/)?(cargo|rustc|rustdoc|bench)(\s|$))|/target/\S*/(deps/|bench)", l)]

def step(label, variant, args):
    env = dict(os.environ, CARGO_TARGET_DIR=f"{W}/target/m-{variant}")
    if variant == "off":
        env["CARGO_PROFILE_DEV_LTO"] = "off"
    with open(LOCK, "a") as lk:
        fcntl.flock(lk, fcntl.LOCK_EX)
        waited = 0
        while others():
            time.sleep(10)
            waited += 10
        load = os.getloadavg()[0]
        before = resource.getrusage(resource.RUSAGE_CHILDREN).ru_utime
        t = time.monotonic()
        p = subprocess.run(["nice", "-n", "19", "cargo"] + args, cwd=W, env=env, capture_output=True, text=True)
        wall = time.monotonic() - t
        user = resource.getrusage(resource.RUSAGE_CHILDREN).ru_utime - before
        during = len(others())
    extra = ""
    if "--no-fail-fast" in args:
        r = re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored", p.stdout)
        extra = f" | {sum(int(x[0]) for x in r)} passed {sum(int(x[1]) for x in r)} failed {sum(int(x[2]) for x in r)} ignored"
        with open(f"{S}/run-{variant}.log", "w") as f:
            f.write(p.stdout + p.stderr)
    log(f"{variant} | {label} | {wall:.2f} s wall | {user:.1f} s user | rc {p.returncode} | load {load:.2f} | waited {waited} s | others after {during}{extra}")
    if p.returncode:
        log(p.stderr[-2000:])
        sys.exit(1)

def edit(path, old, new):
    p = os.path.join(W, path)
    s = open(p).read()
    assert s.count(old) == 1, (path, old)
    open(p, "w").write(s.replace(old, new))

def restore():
    subprocess.run(["git", "-C", W, "checkout", "--"] + FILES, check=True)

BUILD = ["test", "--workspace", "--no-run"]
RUN = ["test", "--workspace", "--no-fail-fast"]
log("# HEAD " + subprocess.check_output(["git", "-C", W, "rev-parse", "--short", "HEAD"], text=True).strip())
try:
    for r, order in enumerate((["thin", "off"], ["off", "thin"]), 1):
        for v in order:
            shutil.rmtree(f"{W}/target/m-{v}", ignore_errors=True)
            step(f"clean build {r}", v, BUILD)
    for r, order in enumerate((["thin", "off"], ["off", "thin"], ["thin", "off"], ["off", "thin"]), 0):
        for v in order:
            step(f"full run {r}" + (" (warm-up)" if r == 0 else ""), v, RUN)
    for r, order in enumerate((["thin", "off"], ["off", "thin"], ["thin", "off"]), 1):
        for v in order:
            for name, path, old, new in (
                ("policy edit", FILES[0], "half_on_success { 0.5 }", f"half_on_success {{ 0.4{r} }}"),
                ("engine edit", FILES[1], "death_saves.successes >= 3", f"death_saves.successes >= {15 + r}")):
                edit(path, old, new)
                step(f"{name} {r}", v, BUILD)
                restore()
                step(f"{name} {r} restore", v, BUILD)
finally:
    restore()
log("# done")
