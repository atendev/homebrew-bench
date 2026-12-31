//! The `bench` command line: clap definitions for every command.

use std::path::PathBuf;

use bench_core::{batch, effect::Lighting, spell_panel, encounter::RangeBand, engine::{LegendaryUse, OpportunityAttack}, ENGINE_VERSION};
use clap::{Args, Parser, Subcommand, ValueEnum};

use crate::{encounter_cmd::{parse_legendary, parse_opportunity}, generate, reference_cmd::default_threads, verify};

pub(crate) const DEFAULT_ASSUME_REASON: &str = "set on the bench batch command line";

#[derive(Parser)]
#[command(name = "bench")]
#[command(version = ENGINE_VERSION)]
#[command(about = "One-shot CLI for homebrew-bench combat testing")]
#[command(disable_help_subcommand = true)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: Option<Commands>,
}

#[derive(Args, Clone)]
pub(crate) struct At {
    /// Encounter id; defaults to the most recently started running encounter.
    #[arg(long, short = 'e')]
    pub(crate) encounter: Option<String>,
    /// Refused: homebrew spells are fixed at `bench start`.
    #[arg(long = "spell", hide = true)]
    pub(crate) spell: Vec<String>,
}

#[derive(Args, Clone)]
pub(crate) struct Reason {
    /// Why the agent made this call; written to the log.
    #[arg(long)]
    pub(crate) reason: String,
    /// House rule slug, validated against `./.bench/house-rules/` and `~/.bench/house-rules/`.
    #[arg(long)]
    pub(crate) rule: Option<String>,
}

#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum ZoneAction {
    Enter,
    Leave,
    Move,
}

#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum Band {
    Engaged,
    Near,
    Far,
}

impl From<Band> for RangeBand {
    fn from(band: Band) -> Self {
        match band {
            Band::Engaged => RangeBand::Engaged,
            Band::Near => RangeBand::Near,
            Band::Far => RangeBand::Far,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum DiceMode {
    Engine,
    Ask,
}

#[derive(Clone, Copy, ValueEnum)]
#[value(rename_all = "snake_case")]
pub(crate) enum LightingArg {
    Unspecified,
    DimLight,
    BrightLight,
    Sunlight,
    Darkness,
}

impl From<LightingArg> for Lighting {
    fn from(arg: LightingArg) -> Self {
        match arg {
            LightingArg::Unspecified => Lighting::Unspecified,
            LightingArg::DimLight => Lighting::DimLight,
            LightingArg::BrightLight => Lighting::BrightLight,
            LightingArg::Sunlight => Lighting::Sunlight,
            LightingArg::Darkness => Lighting::Darkness,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum Output {
    Home,
    Workspace,
}

#[derive(Subcommand)]
pub(crate) enum Commands {
    /// Show help. Use `--json` for the machine-readable command catalog.
    Help {
        /// Output machine-readable command catalog.
        #[arg(long)]
        json: bool,
    },
    /// Print JSON Schema or validate a monster stat block file.
    Schema {
        #[command(subcommand)]
        action: SchemaAction,
    },
    /// Start a live encounter and roll initiative.
    Start {
        /// Combatants as `[side=]path[@near|far]`. Side defaults to `party` for
        /// stat blocks with a class and `monsters` otherwise.
        #[arg(required = true)]
        combatants: Vec<String>,
        /// Combatant id or side id that starts surprised. Repeatable.
        #[arg(long)]
        surprised: Vec<String>,
        /// Seed for the encounter's ChaCha8 stream; fresh entropy if omitted.
        #[arg(long)]
        seed: Option<u64>,
        /// Who rolls PC dice.
        #[arg(long, value_enum, default_value = "engine")]
        pc_dice: DiceMode,
        /// The whole encounter's lighting; lighting traits are off when unspecified.
        #[arg(long, value_enum, default_value = "unspecified")]
        lighting: LightingArg,
        /// Where to write the state file and log; defaults to `config.toml`.
        #[arg(long, value_enum)]
        output: Option<Output>,
        /// Roll one initiative per side instead of per combatant.
        #[arg(long)]
        group_initiative: bool,
        /// Readable encounter id; derived from the first monster if omitted.
        #[arg(long)]
        id: Option<String>,
        /// Homebrew spell file the combatants may cast, copied into the encounter. Repeatable.
        #[arg(long = "spell")]
        spell: Vec<String>,
        /// A long spell cast before initiative, as `caster:spell[@slot][:target,target]`; either
        /// side. Name no target for a spell that affects its caster alone or leaves no effect. Repeatable.
        #[arg(long = "pre-cast")]
        pre_cast: Vec<String>,
    },
    /// Take an action, such as an attack, on the active combatant's turn.
    Action {
        actor: String,
        action: String,
        /// Target combatant ids.
        targets: Vec<String>,
        /// Spell slot level for every leveled spell the action casts, for a stat block with spell slots.
        #[arg(long)]
        slot: Option<u8>,
        /// Spend the extra action a modifier grants (Haste) instead of the action; Haste's allows one attack.
        #[arg(long)]
        extra: bool,
        /// The option to take when the action holds a choice, such as `blinded`.
        #[arg(long)]
        choose: Option<String>,
        #[command(flatten)]
        at: At,
    },
    /// Move a combatant to a range band, relative to one target or to everyone.
    Move {
        actor: String,
        #[arg(value_enum)]
        band: Band,
        /// Move relative to this combatant only. Required to move to engaged.
        #[arg(long)]
        target: Option<String>,
        /// Feet spent; defaults to the remaining walking speed.
        #[arg(long)]
        feet: Option<u32>,
        /// A creature whose reach the move leaves takes its Opportunity Attack,
        /// with its first at-will melee attack or the named one. Repeat to name
        /// several; they resolve in the order given, before the move.
        #[arg(long, value_name = "REACTOR[:ATTACK]", value_parser = parse_opportunity)]
        opportunity: Vec<OpportunityAttack>,
        #[command(flatten)]
        at: At,
    },
    /// Take the Disengage action: the actor's moves this turn provoke no Opportunity Attacks.
    Disengage {
        actor: String,
        /// Spend the extra action a modifier grants (Haste) instead of the action.
        #[arg(long)]
        extra: bool,
        #[command(flatten)]
        at: At,
    },
    /// Spend the action on the escape check a condition or modifier names, to end it on the actor.
    Escape {
        actor: String,
        /// The condition to escape, such as `restrained`; the actor's first escapable one by default,
        /// else its first escapable modifier.
        #[arg(long)]
        condition: Option<String>,
        /// The ability whose modifier to escape, such as `phantasmal-force`.
        #[arg(long, conflicts_with = "condition")]
        ability: Option<String>,
        #[command(flatten)]
        at: At,
    },
    /// Put a creature into a zone or take it out, or move a zone with the caster's granted action.
    Zone {
        /// `enter`, `leave` or `move`.
        action: ZoneAction,
        /// A zone id (`zone-1`), or the spell's id when only one of its zones is up.
        zone: String,
        /// One creature to `enter` or `leave`; for `move`, the new roster, naming the creature rammed first.
        creatures: Vec<String>,
        #[command(flatten)]
        at: At,
    },
    /// Answer the pending prompt.
    Respond {
        /// Die faces or choices the prompt asks for.
        values: Vec<u32>,
        /// Decline the prompt; for dice prompts the engine rolls the rest, and a
        /// reaction prompt passes its window.
        #[arg(long)]
        decline: bool,
        /// Take the reaction a reaction prompt offers. Name its id when more than one is offered.
        #[arg(long, value_name = "ID", num_args = 0..=1, default_missing_value = "")]
        take: Option<String>,
        #[command(flatten)]
        at: At,
    },
    /// End the active turn. Legendary actions named with --legendary resolve
    /// after the turn ends and before the next one starts.
    EndTurn {
        /// A legendary action taken between the turns, at the listed targets.
        /// Repeat for several; they resolve in the order given and each costs
        /// one use. Any that is not allowed fails the whole command.
        #[arg(long, value_name = "HOLDER:ACTION[=TARGET,...]", value_parser = parse_legendary)]
        legendary: Vec<LegendaryUse>,
        #[command(flatten)]
        at: At,
    },
    /// End the encounter early as agent judgment.
    End {
        #[arg(long)]
        reason: String,
        #[command(flatten)]
        at: At,
    },
    /// Print a spell's cast card: level, casting time, effects at the cast level, how many target ids `bench action` takes, and every agent clause.
    Spell {
        /// Spell id, from the SRD effects file or a homebrew spell file.
        spell_id: String,
        /// Combatant in a running encounter whose save DC, attack bonus and slots the card reads. Homebrew spells then come from the encounter.
        #[arg(long)]
        caster: Option<String>,
        /// Slot level to cast at; defaults to the level the caster's stat block casts it at, else the spell's own.
        #[arg(long)]
        slot: Option<u8>,
        /// Encounter to read; defaults to the most recently started running encounter when --caster is given.
        #[arg(long, short = 'e')]
        encounter: Option<String>,
        /// Homebrew spell file to read when no encounter is used. Repeatable.
        #[arg(long = "spell")]
        spell: Vec<String>,
    },
    /// Print the encounter digest.
    State {
        /// Apply the public view filter.
        #[arg(long)]
        public: bool,
        #[command(flatten)]
        at: At,
    },
    /// List encounters in the index.
    List,
    /// Prune ended encounters per `config.toml`.
    Clean,
    /// Override a state field at a dotted path, such as `goblin-2.hp 14`.
    Override {
        path: String,
        /// New value as JSON; bare words are strings.
        #[arg(required_unless_present = "clear", conflicts_with = "clear")]
        value: Option<String>,
        /// Clear the field instead of setting it.
        #[arg(long)]
        clear: bool,
        /// Record the override as a standing assumption; later log lines about its subject name it.
        #[arg(long)]
        standing: bool,
        #[command(flatten)]
        why: Reason,
        #[command(flatten)]
        at: At,
    },
    /// Roll a dice expression from the encounter's stream as agent judgment.
    Roll {
        expression: String,
        #[command(flatten)]
        why: Reason,
        #[command(flatten)]
        at: At,
    },
    /// Add a combatant mid-fight.
    Add {
        stat_block: String,
        #[arg(long)]
        side: String,
        #[arg(long, value_enum, conflicts_with = "engaged_with")]
        band: Option<Band>,
        #[arg(long)]
        engaged_with: Option<String>,
        #[command(flatten)]
        at: At,
    },
    /// Remove a combatant mid-fight.
    Remove {
        id: String,
        #[arg(long)]
        reason: String,
        #[command(flatten)]
        at: At,
    },
    /// Revert the last mutating command.
    Undo {
        #[command(flatten)]
        at: At,
    },
    /// Re-execute the command history and compare state hashes.
    Replay {
        #[command(flatten)]
        at: At,
    },
    /// Run a batch of fights for one monster against a party and write the report, or with
    /// `--test-spell`, measure one spell's lift against the spell panel.
    Batch {
        /// Monster stat block path, or an SRD fixture id such as `ogre`. Omit with `--test-spell`.
        #[arg(required_unless_present = "test_spell", conflicts_with = "test_spell")]
        monster: Option<String>,
        /// Measure this spell's lift instead of a monster: an SRD spell id, or the id in a `--spell` file.
        #[arg(long)]
        test_spell: Option<String>,
        /// With `--test-spell --fight`, the party level of the row to replay.
        #[arg(long, requires_all = ["test_spell", "fight"])]
        row: Option<u8>,
        /// With `--test-spell --fight`, the panel member to replay, as `<fixture id>:single` or `<fixture id>:group`.
        #[arg(long, requires_all = ["test_spell", "fight"])]
        member: Option<String>,
        /// Worker threads; defaults to 4, or the core count if lower. The thread count never changes a result.
        #[arg(long, default_value_t = default_threads())]
        threads: usize,
        /// Party level or range, such as `5` or `1-20`.
        #[arg(long, default_value = "1-20")]
        levels: String,
        /// Fights per level.
        #[arg(long, default_value_t = batch::DEFAULT_FIGHTS)]
        fights: u32,
        /// Round cap; a fight that reaches it is a stalemate.
        #[arg(long, default_value_t = batch::DEFAULT_MAX_ROUNDS)]
        max_rounds: u32,
        /// Party folder name, from `./.bench/parties/<name>/` then `~/.bench/parties/<name>/`.
        #[arg(long)]
        party: Option<String>,
        /// Master seed; fresh entropy if omitted. Always echoed in the output.
        #[arg(long)]
        seed: Option<u64>,
        /// Replay one fight by its global index and print its full log. Needs `--seed`, or with `--test-spell`, `--row` and `--member`.
        #[arg(long)]
        fight: Option<u64>,
        /// Standing assumption `path=value`, such as `abilities.swallow=ignored` or `policy.weights.control=0.5`. Repeatable.
        #[arg(long)]
        assume: Vec<String>,
        /// Reason recorded for every `--assume`.
        #[arg(long, default_value = DEFAULT_ASSUME_REASON)]
        assume_reason: String,
        /// JSON file holding a list of `{path, value, reason}` standing assumptions.
        #[arg(long)]
        assumptions: Option<String>,
        /// Every fight's lighting; lighting traits are off when unspecified.
        #[arg(long, value_enum, default_value = "unspecified")]
        lighting: LightingArg,
        /// Homebrew spell file a combatant may cast. Repeatable. Each clause needs an `--assume spells.<id>.agent_clauses.<n>=...` or `spells.<id>.upcast_clause=...`.
        #[arg(long = "spell")]
        spell: Vec<String>,
        /// With `--test-spell`, run every control fight instead of reading the stored control rows.
        #[arg(long, hide = true, requires = "test_spell")]
        live_control: bool,
        /// Folder for `report.html` and `logs/`; defaults to `reports/<monster>-seed-<seed>/` under the output directory.
        #[arg(long)]
        out: Option<PathBuf>,
        /// Where the default report folder lives; defaults to `config.toml`.
        #[arg(long, value_enum)]
        output: Option<Output>,
    },
    /// Read-only view of the SRD fixtures embedded in `bench`.
    Fixture {
        #[command(subcommand)]
        action: FixtureAction,
    },
    /// Read-only view of the standard party embedded in `bench`.
    Party {
        #[command(subcommand)]
        action: PartyAction,
    },
    /// Inspect or regenerate the CR baseline curve.
    Baseline {
        #[command(subcommand)]
        action: BaselineAction,
    },
    /// Print the plain-text log.
    Log {
        /// Apply the public view filter.
        #[arg(long)]
        public: bool,
        #[command(flatten)]
        at: At,
    },
}

#[derive(Subcommand)]
pub(crate) enum FixtureAction {
    /// List embedded fixture ids with name and challenge rating.
    List,
    /// Print one embedded fixture stat block.
    Show {
        /// Fixture id, such as `ogre`.
        id: String,
    },
}

#[derive(Subcommand)]
pub(crate) enum PartyAction {
    /// Print the embedded standard party stat blocks.
    Show {
        /// Only this party level.
        #[arg(long, value_parser = clap::value_parser!(u8).range(1..=20))]
        level: Option<u8>,
    },
}

#[derive(clap::Args)]
pub(crate) struct StatusArgs {
    /// Also compare the spell lift table's fingerprints.
    #[arg(long)]
    pub(crate) spells: bool,
    /// Read `curve.json`, `spell-panel.json` and `spell-lift.json` from this folder, such as `data/baseline` in a checkout, instead of the copies embedded in this binary.
    #[arg(long)]
    pub(crate) tables: Option<PathBuf>,
}

#[derive(Subcommand)]
pub(crate) enum BaselineAction {
    /// Report the embedded baseline's input fingerprints against the ones this binary computes now, or against the committed tables in `--tables`. Always exits 0 when it can read the tables.
    Status(StatusArgs),
    /// The same report as `status`, but exits non-zero with `stale_baseline` when any table has a stale row. No simulation: the gate before a batch merge.
    Check(StatusArgs),
    /// Re-simulate committed rows at their stored fight count and fail when any row moved.
    Verify(verify::VerifyArgs),
    /// Dev only: stamp a curve written before row fingerprints with the fingerprints its rows have now, without fighting. Refuses rows the spell changes since then reach.
    #[command(hide = true)]
    StampCurve {
        /// The effects file the legacy curve was fought under.
        #[arg(long)]
        old_effects: PathBuf,
        /// The legacy curve to stamp, in place.
        #[arg(long, default_value = "data/baseline/curve.json")]
        curve: PathBuf,
        /// The commit whose engine fought the legacy curve.
        #[arg(long)]
        adopted_from: String,
        /// The crate version of that engine.
        #[arg(long)]
        engine_version: String,
        /// The rules epoch the legacy curve was fought under.
        #[arg(long, default_value_t = 1)]
        rules_epoch: u32,
    },
    /// Fight every embedded fixture against the standard party and write the curve, or with `--spells` fight every modeled SRD spell against the spell panel and write the spell lift table. The spell panel is read from disk, so a fresh panel needs no rebuild.
    Generate {
        /// Where to write it; defaults to `data/baseline/curve.json`, or `data/baseline/spell-lift.json` with `--spells`, in the checkout the current directory is in.
        #[arg(long)]
        out: Option<PathBuf>,
        /// Write the spell lift table instead of the curve.
        #[arg(long)]
        spells: bool,
        /// With `--spells`, the spell panel to fight against; defaults to `data/baseline/spell-panel.json` in the checkout the current directory is in.
        #[arg(long)]
        panel: Option<PathBuf>,
        /// Fights per fixture and party level, or per panel member with `--spells`.
        #[arg(long, default_value_t = batch::DEFAULT_FIGHTS)]
        fights: u32,
        /// Base seed; each fixture derives its own from it and its id. The spell table takes its seeds from the panel.
        #[arg(long)]
        seed: Option<u64>,
        /// Worker threads; defaults to 4, or the core count if lower.
        #[arg(long, default_value_t = default_threads())]
        threads: usize,
        #[command(flatten)]
        run: generate::Run,
    },
    /// Fight every embedded fixture against the control party at each spell lift level and write the spell panel.
    Panel {
        /// Where to write the panel; defaults to `data/baseline/spell-panel.json` in the checkout the current directory is in.
        #[arg(long)]
        out: Option<PathBuf>,
        /// Fights per fixture, shape and party level.
        #[arg(long, default_value_t = batch::DEFAULT_FIGHTS)]
        fights: u32,
        /// Base seed; each member derives its own from it, its id and its shape.
        #[arg(long, default_value_t = spell_panel::DEFAULT_BASE_SEED)]
        seed: u64,
        /// Worker threads; defaults to 4, or the core count if lower.
        #[arg(long, default_value_t = default_threads())]
        threads: usize,
        /// Choose every member afresh, instead of keeping those still in the band. Current cells are not fought again.
        #[arg(long)]
        repick: bool,
        #[command(flatten)]
        run: generate::Run,
    },
    /// Dev only: stamp the spell panel and named SRD spells' lift rows with the fingerprints their inputs give now, without fighting. Each stamped row is recorded as adopted.
    #[command(hide = true)]
    StampSpells {
        /// Stamp every panel level in place.
        #[arg(long)]
        panel: bool,
        /// An SRD spell id whose lift rows to stamp; repeat for several.
        #[arg(long = "lift")]
        lift: Vec<String>,
        /// Why these rows may be adopted rather than fought, printed with each stamp.
        #[arg(long)]
        because: String,
        #[arg(long, default_value = "data/baseline/spell-panel.json")]
        panel_file: PathBuf,
        #[arg(long, default_value = "data/baseline/spell-lift.json")]
        lift_file: PathBuf,
    },
}

#[derive(Subcommand)]
pub(crate) enum SchemaAction {
    /// Print the JSON Schema for the monster stat block.
    Monster,
    /// Print the JSON Schema for a spell entry, as in the spell effects file or a homebrew spell file.
    Spell,
    /// Validate a stat block JSON file.
    Validate {
        /// Path to the stat block JSON file.
        path: String,
        /// Homebrew spell file the stat block may cast. Repeatable.
        #[arg(long = "spell")]
        spell: Vec<String>,
    },
}

pub(crate) struct BatchArgs {
    pub(crate) monster: Option<String>,
    pub(crate) test_spell: Option<String>,
    pub(crate) row: Option<u8>,
    pub(crate) member: Option<String>,
    pub(crate) threads: usize,
    pub(crate) levels: String,
    pub(crate) fights: u32,
    pub(crate) max_rounds: u32,
    pub(crate) party: Option<String>,
    pub(crate) seed: Option<u64>,
    pub(crate) fight: Option<u64>,
    pub(crate) assume: Vec<String>,
    pub(crate) assume_reason: String,
    pub(crate) assumptions: Option<String>,
    pub(crate) lighting: LightingArg,
    pub(crate) spell: Vec<String>,
    pub(crate) live_control: bool,
    pub(crate) out: Option<PathBuf>,
    pub(crate) output: Option<Output>,
}
