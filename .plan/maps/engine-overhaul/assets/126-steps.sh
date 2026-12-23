# Steps timed for ticket 126. Each block ran as its own script after sourcing 126-measure.sh; builds.sh ran inside a `git archive HEAD` copy in target/m126/src.

## builds.sh
cd "$(git rev-parse --show-toplevel)"; . .plan/maps/engine-overhaul/assets/126-measure.sh
cd target/m126/src
edit() { case $1 in engine) f=bench-core/src/engine/turn.rs; a='death_saves.successes >= 3'; b='death_saves.successes >= 4';; policy) f=bench-core/src/tactics/value.rs; a='half_on_success { 0.5 }'; b='half_on_success { 0.4 }';; esac
  grep -qF "$a" $f || { echo "no probe $1"; exit 1; }; cp $f $f.orig; sed -i "s/$a/$b/" $f; cmp -s $f $f.orig && { echo "probe $1 did nothing"; exit 1; }; }
restore() { mv $f.orig $f; touch $f; }
series() { # <name> <target> <cargo args...>
  local n=$1; export CARGO_TARGET_DIR=$ROOT/target/m126/$2; shift 2
  for i in 1 2; do rm -rf "$CARGO_TARGET_DIR"; m "$n-clean-$i" cargo "$@"; done
  m "$n-current" cargo "$@"
  for k in engine policy; do for i in 1 2 3; do edit $k; m "$n-$k-edit-$i" cargo "$@"; restore; m "$n-$k-restore-$i" cargo "$@"; done; done; }
series fast t-fast build --profile fast -p bench
series libtest t-lib test -p bench-core --lib --no-run
series alltest t-all test --no-run

## tiers.sh
cd "$(git rev-parse --show-toplevel)"; . .plan/maps/engine-overhaul/assets/126-measure.sh
m build-testbins cargo test --no-run
m build-fast cargo build --profile fast -p bench
m build-release cargo build --release -p bench
m build-debug cargo build -p bench
for i in 1 2 3; do
  m skill-$i cargo test -p bench --test skill
  m lib-$i cargo test -p bench-core --lib
  for mod in engine tactics live batch spell_lift; do m $mod-$i cargo test -p bench-core --lib $mod::; done
  m cli-$i cargo test -p bench --test cli
  m calib-$i cargo test -p bench-core --test calibration
  m calib-ignored-$i cargo test -p bench-core --test calibration -- --ignored
  m fingerprint-$i cargo test -p bench-core --lib -- --ignored row_fingerprint
  m check-$i target/release/bench baseline check --spells
done
for i in 1 2 3; do m full-$i cargo test --no-fail-fast; done
m calib-fastprof-build cargo test --profile fast -p bench-core --test calibration --no-run
for i in 1 2 3; do m calib-fastprof-ignored-$i cargo test --profile fast -p bench-core --test calibration -- --ignored; done

## drive.sh
cd "$(git rev-parse --show-toplevel)"; . .plan/maps/engine-overhaul/assets/126-measure.sh
R=target/release/bench
for i in 1 2 3; do
  for p in debug fast release; do m curve1-t4-$p-$i target/$p/bench baseline generate --fights 1 --threads 4 --out $OUT/curve-$p.json; rm -f $OUT/curve-$p.json*; done
  m curve1-t1-release-$i $R baseline generate --fights 1 --threads 1 --out $OUT/curve-t1.json; rm -f $OUT/curve-t1.json*
  m rows-exact-$i $R baseline verify --threads 4 --rows "$(for l in $(seq 1 20); do printf 'curve ogre level %s,' $l; done)lift sleep at level 1 for party level 1,panel hezrou single level 5"
  m row-curve-$i $R baseline verify --threads 1 --rows "curve ogre level 3"
  m row-panel-$i $R baseline verify --threads 1 --rows "panel hezrou single level 5"
  m row-lift-$i $R baseline verify --threads 4 --rows "lift sleep at level 1 for party level 1"
  m status-$i $R baseline status --spells
done
for i in 1 2 3; do m sample15-$i $R baseline verify --sample 15 --seed $i --threads 4; done

## journey.sh
cd "$(git rev-parse --show-toplevel)"; V=.agents/skills/verify-homebrew-bench/scripts/vb; name=$1
$V new t126-$name
[ $name = live-encounter ] && $V sh striker-pre -- true
[ $name = spell-intake ] && $V sh striker -- '$BENCH party show --level 5 | jq -e ".data.members[] | select(.id==\"standard-striker-05\")" > striker.json'
grep -oE '`\$V [^`]*`' .agents/skills/verify-homebrew-bench/features/$name.md | sed 's/^`//; s/`$//; s/ --heavy//' | grep -vE '^\$V (new|doctor)' > target/m126/$name.cmds
while IFS= read -r c; do eval "$c" </dev/null; done < target/m126/$name.cmds
$V clean
