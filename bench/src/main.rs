//! Thin `bench` CLI binary.
//!
//! Every command starts, does one thing, prints a JSON envelope to stdout, and
//! exits. The binary delegates all rules/state work to `bench-core`.

use std::path::PathBuf;
use std::process;

mod verify;

use bench_core::{
    baseline, embedded,
    effect::Lighting,
    batch::{self, BatchError, BatchSpec},
    config::{Config, OutputTarget},
    encounter::{EncounterState, PcDice, RangeBand, StandingAssumption, PARTY_SIDE},
    engine::{LegendaryUse, OpportunityAttack},
    journal::{self, Journal},
    error::{CodedError, ErrorCode},
    live::{self, Command, Entrant, LiveError, StartSpec},
    log, paths, regen,
    schema::{schema_json, validate_value},
    spell::SpellEffect,
    spell_baseline, spell_lift, spell_panel, spell_report,
    stat_block::StatBlock,
    store::{self, Index, IndexEntry, VersionCheck},
    Envelope, ENGINE_VERSION,
};
use clap::{Args, CommandFactory, Parser, Subcommand, ValueEnum};
use serde::Serialize;
use serde_json::Value;

const DEFAULT_ASSUME_REASON: &str = "set on the bench batch command line";

#[derive(Parser)]
#[command(name = "bench")]
#[command(version = ENGINE_VERSION)]
#[command(about = "One-shot CLI for homebrew-bench combat testing")]
#[command(disable_help_subcommand = true)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Args, Clone)]
struct At {
    /// Encounter id; defaults to the most recently started running encounter.
    #[arg(long, short = 'e')]
    encounter: Option<String>,
    /// Refused: homebrew spells are fixed at `bench start`.
    #[arg(long = "spell", hide = true)]
    spell: Vec<String>,
}

#[derive(Args, Clone)]
struct Reason {
    /// Why the agent made this call; written to the log.
    #[arg(long)]
    reason: String,
    /// House rule slug, validated against `./.bench/house-rules/` and `~/.bench/house-rules/`.
    #[arg(long)]
    rule: Option<String>,
}

#[derive(Clone, Copy, ValueEnum)]
enum ZoneAction {
    Enter,
    Leave,
}

#[derive(Clone, Copy, ValueEnum)]
enum Band {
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
enum DiceMode {
    Engine,
    Ask,
}

#[derive(Clone, Copy, ValueEnum)]
#[value(rename_all = "snake_case")]
enum LightingArg {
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
enum Output {
    Home,
    Workspace,
}

#[derive(Subcommand)]
enum Commands {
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
    /// Spend the action on the escape check a condition names, to end that condition on the actor.
    Escape {
        actor: String,
        /// The condition to escape, such as `restrained`; the actor's first escapable one by default.
        #[arg(long)]
        condition: Option<String>,
        #[command(flatten)]
        at: At,
    },
    /// Put a creature into a zone or take it out, to fire its `enter` or end its membership.
    Zone {
        /// `enter` or `leave`.
        action: ZoneAction,
        /// A zone id (`zone-1`), or the spell's id when only one of its zones is up.
        zone: String,
        creature: String,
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
        /// Worker threads for `--test-spell`; a monster batch ignores it.
        #[arg(long, default_value_t = 4)]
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
enum FixtureAction {
    /// List embedded fixture ids with name and challenge rating.
    List,
    /// Print one embedded fixture stat block.
    Show {
        /// Fixture id, such as `ogre`.
        id: String,
    },
}

#[derive(Subcommand)]
enum PartyAction {
    /// Print the embedded standard party stat blocks.
    Show {
        /// Only this party level.
        #[arg(long, value_parser = clap::value_parser!(u8).range(1..=20))]
        level: Option<u8>,
    },
}

#[derive(Subcommand)]
enum BaselineAction {
    /// Compare the embedded baseline's input fingerprints with the ones this binary computes now, or with the committed tables in `--tables`.
    #[command(alias = "check")]
    Status {
        /// Also compare the spell lift table's fingerprints.
        #[arg(long)]
        spells: bool,
        /// Read `curve.json`, `spell-panel.json` and `spell-lift.json` from this folder, such as `data/baseline` in a checkout, instead of the copies embedded in this binary.
        #[arg(long)]
        tables: Option<PathBuf>,
    },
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
        /// Run every row again instead of reusing the current rows already in `--out`. For a rules epoch or policy change.
        #[arg(long)]
        full: bool,
        /// Ignore the row journal beside `--out` and start clean. Without it a rerun reuses the rows already journaled.
        #[arg(long)]
        discard_journal: bool,
        /// Run a debug build at more than 5 fights; it is about 9x slower than release. Tests use it.
        #[arg(long)]
        allow_debug: bool,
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
        /// Run every row again instead of reusing the current rows already in `--out`. For a rules epoch or policy change.
        #[arg(long)]
        full: bool,
        /// Ignore the row journal beside `--out` and start clean. Without it a rerun reuses the rows already journaled.
        #[arg(long)]
        discard_journal: bool,
        /// Run a debug build at more than 5 fights; it is about 9x slower than release. Tests use it.
        #[arg(long)]
        allow_debug: bool,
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
enum SchemaAction {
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

fn main() {
    let cli = Cli::parse();
    let result = match cli.command {
        Some(Commands::Help { json: true }) => ok(command_catalog()),
        Some(Commands::Help { json: false }) => Err(CodedError::new(
            ErrorCode::InvalidArgument,
            "use --help for usage, or help --json for the command catalog",
        )),
        Some(Commands::Schema { action }) => run_schema(action),
        Some(command) => run(command),
        None => Err(CodedError::new(ErrorCode::InvalidArgument, "no command given; use --help or help --json")),
    };
    match result {
        Ok(output) => {
            println!("{output}");
            process::exit(0);
        }
        Err(err) => {
            let envelope: Envelope<Value> = err.envelope();
            println!("{}", serde_json::to_string_pretty(&envelope).unwrap());
            process::exit(err.code.exit_code());
        }
    }
}

fn ok<T: Serialize>(data: T) -> Result<String, CodedError> {
    serde_json::to_string_pretty(&Envelope::ok(data))
        .map_err(|e| CodedError::new(ErrorCode::Internal, format!("failed to serialize envelope: {e}")))
}

fn cwd() -> Result<PathBuf, CodedError> {
    std::env::current_dir().map_err(|e| CodedError::new(ErrorCode::Internal, format!("no working directory: {e}")))
}

fn config() -> Result<Config, CodedError> {
    Ok(Config::load(paths::config_file()?)?)
}

fn coded(err: LiveError, override_cmd: bool) -> CodedError {
    let code = match &err {
        LiveError::Invalid(_) if override_cmd => ErrorCode::InvalidOverride,
        LiveError::Invalid(_) => ErrorCode::InvalidArgument,
        LiveError::NotFound(_) => ErrorCode::NotFound,
        LiveError::Illegal(_) => ErrorCode::IllegalAction,
        LiveError::Pending(_) => ErrorCode::PendingPrompt,
        LiveError::Ended(_) => ErrorCode::EncounterEnded,
    };
    CodedError::new(code, err.to_string())
}

fn read_stat_block(path: &str) -> Result<StatBlock, CodedError> {
    if !std::path::Path::new(path).exists() {
        if let Some(text) = embedded::stat_block_json(path) {
            return serde_json::from_str(text)
                .map_err(|e| CodedError::new(ErrorCode::Internal, format!("embedded stat block `{path}` is invalid: {e}")));
        }
    }
    let text = std::fs::read_to_string(path)
        .map_err(|e| CodedError::new(ErrorCode::NotFound, format!("failed to read {path}: {e}")))?;
    let value: Value = serde_json::from_str(&text)
        .map_err(|e| CodedError::new(ErrorCode::InvalidJson, format!("invalid json in {path}: {e}")))?;
    let errors = validate_value::<StatBlock>(&value)
        .map_err(|e| CodedError::new(ErrorCode::Internal, format!("failed to validate {path}: {e}")))?;
    if !errors.is_empty() {
        let details = serde_json::to_value(errors).unwrap_or_default();
        return Err(CodedError::new(ErrorCode::SchemaValidationFailed, format!("{path} failed schema validation"))
            .with_details(details));
    }
    serde_json::from_value(value)
        .map_err(|e| CodedError::new(ErrorCode::SchemaValidationFailed, format!("{path} is not a stat block: {e}")))
}

fn parse_opportunity(spec: &str) -> Result<OpportunityAttack, String> {
    let (reactor, attack) = match spec.split_once(':') {
        Some((reactor, attack)) => (reactor, Some(attack)),
        None => (spec, None),
    };
    if reactor.is_empty() || attack.is_some_and(str::is_empty) {
        return Err(format!("`{spec}` is not REACTOR or REACTOR:ATTACK"));
    }
    Ok(OpportunityAttack { reactor_id: reactor.into(), attack_id: attack.map(Into::into) })
}

fn parse_legendary(spec: &str) -> Result<LegendaryUse, String> {
    let bad = || format!("`{spec}` is not HOLDER:ACTION or HOLDER:ACTION=TARGET,...");
    let (declared, targets) = match spec.split_once('=') {
        Some((declared, targets)) => (declared, Some(targets)),
        None => (spec, None),
    };
    let (holder, action) = declared.split_once(':').ok_or_else(bad)?;
    let target_ids: Vec<String> = targets.map(|t| t.split(',').map(str::to_string).collect()).unwrap_or_default();
    if holder.is_empty() || action.is_empty() || target_ids.iter().any(String::is_empty) {
        return Err(bad());
    }
    Ok(LegendaryUse { holder_id: holder.into(), action_id: action.into(), target_ids })
}

fn parse_entrant(spec: &str) -> Result<Entrant, CodedError> {
    let (side, rest) = match spec.split_once('=') {
        Some((side, rest)) => (Some(side.to_string()), rest),
        None => (None, spec),
    };
    let (path, band) = match rest.rsplit_once('@') {
        Some((path, "near")) => (path, RangeBand::Near),
        Some((path, "far")) => (path, RangeBand::Far),
        Some((_, other)) => {
            return Err(CodedError::new(
                ErrorCode::InvalidArgument,
                format!("`{other}` in `{spec}` is not a starting band; use near or far"),
            ))
        }
        None => (rest, RangeBand::Near),
    };
    let stat_block = read_stat_block(path)?;
    let side = side.unwrap_or_else(|| if stat_block.class.is_some() { PARTY_SIDE } else { "monsters" }.into());
    Ok(Entrant { stat_block, side, band })
}

fn run(command: Commands) -> Result<String, CodedError> {
    match command {
        Commands::Start { combatants, surprised, seed, pc_dice, lighting, output, group_initiative, id, spell, pre_cast } => {
            let entrants = combatants.iter().map(|c| parse_entrant(c)).collect::<Result<Vec<_>, _>>()?;
            let pre_casts = pre_cast
                .iter()
                .map(|d| d.parse())
                .collect::<Result<Vec<bench_core::pre_cast::Declaration>, _>>()
                .map_err(|e| CodedError::new(ErrorCode::InvalidArgument, e))?;
            let homebrew_spells =
                bench_core::spell::load_homebrew(&spell).map_err(|e| CodedError::new(ErrorCode::InvalidArgument, e))?;
            let cwd = cwd()?;
            let config = config()?;
            let output = match output {
                Some(Output::Home) => OutputTarget::Home,
                Some(Output::Workspace) => OutputTarget::Workspace,
                None => config.output,
            };
            let dir = paths::encounters_dir(output, &cwd)?;
            let mut index = Index::load()?;
            if !config.keep_encounters {
                prune(&mut index, config.delete_logs)?;
            }
            let id = match id {
                Some(id) if index.find(&id).is_some() || store::files_for(&dir, &id).1.exists() => {
                    return Err(CodedError::new(ErrorCode::InvalidArgument, format!("encounter `{id}` already exists")))
                }
                Some(id) => id,
                None => {
                    let stem = entrants
                        .iter()
                        .find(|e| e.side != PARTY_SIDE)
                        .or(entrants.first())
                        .map(|e| e.stat_block.id.clone())
                        .unwrap_or_default();
                    index.next_id(&stem, &dir)
                }
            };
            let spec = StartSpec {
                id: id.clone(),
                origin_directory: cwd.display().to_string(),
                entrants,
                seed: seed.unwrap_or_else(rand::random),
                surprised,
                individual_initiative: !group_initiative,
                pc_dice: match pc_dice {
                    DiceMode::Engine => PcDice::Engine,
                    DiceMode::Ask => PcDice::Ask,
                },
                lighting: lighting.into(),
                reaction_windows: true,
                spell_cast_windows: true,
                teleport_near: true,
                long_durations: true,
                round_durations: true,
                flat_save_bonuses: true,
                repeat_saves: true,
                end_of_turn_repeat_saves: true,
                delayed_effects: true,
                homebrew_spells,
                pre_casts,
            };
            let (state, outcome) = live::start(spec).map_err(|e| coded(e, false))?;
            let (state_path, log_path) = store::files_for(&dir, &id);
            let entry = IndexEntry {
                id,
                state_path,
                log_path,
                origin_directory: state.origin_directory.clone(),
                started_unix: store::now_unix(),
                ended: false,
            };
            store::save(&state, &entry)?;
            index.upsert(entry);
            index.save()?;
            ok(outcome)
        }
        Commands::Action {
            actor,
            action,
            targets,
            slot,
            extra,
            at,
        } => step(
            &at,
            Command::Action {
                actor,
                action,
                targets,
                slot,
                extra,
            },
        ),
        Commands::Disengage { actor, extra, at } => step(&at, Command::Disengage { actor, extra }),
        Commands::Escape { actor, condition, at } => {
            let condition = condition
                .map(|name| {
                    serde_json::from_value(serde_json::Value::String(name.to_lowercase()))
                        .map_err(|_| CodedError::new(ErrorCode::InvalidArgument, format!("{name} is not a condition")))
                })
                .transpose()?;
            step(&at, Command::Escape { actor, condition })
        }
        Commands::Zone { action, zone, creature, at } => step(&at, Command::Zone { zone, creature, enter: matches!(action, ZoneAction::Enter) }),
        Commands::Move { actor, band, target, feet, opportunity, at } => {
            step(&at, Command::Move { actor, target, band: band.into(), feet, opportunity })
        }
        Commands::Respond { values, decline, take, at } => step(&at, Command::Respond { values, decline, take }),
        Commands::EndTurn { legendary, at } => step(&at, Command::EndTurn { legendary }),
        Commands::End { reason, at } => step(&at, Command::End { reason }),
        Commands::Override { path, value, clear: _, standing, why, at } => {
            check_rule(&why.rule)?;
            let value = value.map(|v| serde_json::from_str(&v).unwrap_or(Value::String(v)));
            step(&at, Command::Override { path, value, reason: why.reason, rule: why.rule, standing })
        }
        Commands::Roll { expression, why, at } => {
            check_rule(&why.rule)?;
            step(&at, Command::Roll { expression, reason: why.reason, rule: why.rule })
        }
        Commands::Add { stat_block, side, band, engaged_with, at } => {
            let stat_block = Box::new(read_stat_block(&stat_block)?);
            step(&at, Command::Add { stat_block, side, band: band.map(Into::into), engaged_with })
        }
        Commands::Remove { id, reason, at } => step(&at, Command::Remove { id, reason }),
        Commands::Undo { at } => step(&at, Command::Undo),
        Commands::Spell { spell_id, caster, slot, encounter, spell } => run_spell(&spell_id, caster, slot, encounter, spell),
        Commands::State { public, at } => {
            let (_, state) = open(&at, VersionCheck::Require)?;
            ok(serde_json::json!({
                "encounter": state.id,
                "digest": live::digest_of(&state, public),
                "pending": if public { None } else { state.pending.clone() },
            }))
        }
        Commands::Log { public, at } => {
            let (entry, state) = open(&at, VersionCheck::Require)?;
            let text = if public { log::render_public(&state.log) } else { log::render(&state.log) };
            let mut out = serde_json::json!({ "encounter": state.id, "public": public, "log": text });
            if !public {
                out["log_path"] = serde_json::to_value(&entry.log_path).unwrap_or_default();
            }
            ok(out)
        }
        Commands::Replay { at } => {
            let (_, state) = open(&at, VersionCheck::Ignore)?;
            ok(live::replay(&state))
        }
        Commands::List => {
            let index = Index::load()?;
            let rows: Vec<Value> = index
                .encounters
                .iter()
                .map(|e| {
                    serde_json::json!({
                        "id": e.id,
                        "origin_directory": e.origin_directory,
                        "started_unix": e.started_unix,
                        "ended": e.ended,
                        "state_path": e.state_path,
                        "log_path": e.log_path,
                        "state_exists": e.state_path.exists(),
                    })
                })
                .collect();
            ok(serde_json::json!({ "encounters": rows }))
        }
        Commands::Clean => {
            let config = config()?;
            let mut index = Index::load()?;
            let removed = prune(&mut index, config.delete_logs)?;
            ok(serde_json::json!({ "removed": removed, "logs_deleted": config.delete_logs }))
        }
        Commands::Batch { monster, test_spell, row, member, threads, levels, fights, max_rounds, party, seed, fight, assume, assume_reason, assumptions, lighting, spell, out, output } => {
            run_batch(BatchArgs { monster, test_spell, row, member, threads, levels, fights, max_rounds, party, seed, fight, assume, assume_reason, assumptions, lighting, spell, out, output })
        }
        Commands::Fixture { action } => run_fixture(action),
        Commands::Party { action } => run_party(action),
        Commands::Baseline { action } => run_baseline(action),
        Commands::Help { .. } | Commands::Schema { .. } => unreachable!("handled in main"),
    }
}

/// Delete ended encounters, and entries whose state file is gone.
fn prune(index: &mut Index, delete_logs: bool) -> Result<Vec<String>, CodedError> {
    let mut removed = Vec::new();
    for entry in &index.encounters {
        if entry.ended || !entry.state_path.exists() {
            store::delete(entry, delete_logs)?;
            removed.push(entry.id.clone());
        }
    }
    index.encounters.retain(|e| !removed.contains(&e.id));
    index.save()?;
    Ok(removed)
}

fn check_rule(rule: &Option<String>) -> Result<(), CodedError> {
    match rule {
        Some(slug) => store::validate_rule(slug, &cwd()?),
        None => Ok(()),
    }
}

fn open(at: &At, version: VersionCheck) -> Result<(IndexEntry, EncounterState), CodedError> {
    if !at.spell.is_empty() {
        return Err(CodedError::new(
            ErrorCode::InvalidArgument,
            "--spell only works on `bench start`: a running encounter's homebrew spells are fixed when it starts, so start a new encounter with --spell",
        ));
    }
    let index = Index::load()?;
    let entry = index.resolve(at.encounter.as_deref())?.clone();
    let state = store::load(&entry.state_path, version)?;
    Ok((entry, state))
}

/// The cast card. With --caster or --encounter it reads the encounter's spell book and the
/// caster's numbers; otherwise the SRD and any --spell files.
fn run_spell(spell_id: &str, caster: Option<String>, slot: Option<u8>, encounter: Option<String>, spell: Vec<String>) -> Result<String, CodedError> {
    let invalid = |e: String| CodedError::new(ErrorCode::InvalidArgument, e);
    if caster.is_none() && encounter.is_none() {
        let homebrew = bench_core::spell::load_homebrew(&spell).map_err(invalid)?;
        let book = bench_core::spell::SpellBook::new(&homebrew).map_err(|e| CodedError::new(ErrorCode::Internal, e.to_string()))?;
        let entry = book.get(spell_id).ok_or_else(|| {
            let files = if spell.is_empty() { "no --spell file was given".to_string() } else { format!("the --spell files read were {}", spell.join(", ")) };
            CodedError::new(
                ErrorCode::NotFound,
                format!("spell `{spell_id}` is in neither data/spells/effects.json nor a --spell file ({files}); pass the homebrew spell's file with --spell"),
            )
        })?;
        return ok(bench_core::cast_card::card(entry, None, slot).map_err(invalid)?);
    }
    let (_, state) = open(&At { encounter, spell }, VersionCheck::Require)?;
    let book = state.spell_book().map_err(|e| CodedError::new(ErrorCode::Internal, e.to_string()))?;
    let entry = book.get(spell_id).ok_or_else(|| {
        CodedError::new(
            ErrorCode::NotFound,
            format!(
                "spell `{spell_id}` is in neither data/spells/effects.json nor encounter {}'s homebrew spells, which come from the --spell files given to `bench start`",
                state.id
            ),
        )
    })?;
    let caster = match caster.as_deref() {
        Some(id) => Some(
            bench_core::cast_card::CardCaster::find(&state, id)
                .ok_or_else(|| CodedError::new(ErrorCode::NotFound, format!("combatant {id} is not in encounter {}", state.id)))?,
        ),
        None => None,
    };
    let mut card = bench_core::cast_card::card(entry, caster, slot).map_err(invalid)?;
    bench_core::cast_card::flag_gated_out(&mut card, &state);
    ok(card)
}

fn step(at: &At, cmd: Command) -> Result<String, CodedError> {
    let override_cmd = matches!(cmd, Command::Override { .. });
    let (mut entry, mut state) = open(at, VersionCheck::Require)?;
    let outcome = live::execute(&mut state, cmd).map_err(|e| coded(e, override_cmd))?;
    store::save(&state, &entry)?;
    if entry.ended != state.ended.is_some() {
        entry.ended = state.ended.is_some();
        let mut index = Index::load()?;
        index.upsert(entry);
        index.save()?;
    }
    ok(outcome)
}

struct BatchArgs {
    monster: Option<String>,
    test_spell: Option<String>,
    row: Option<u8>,
    member: Option<String>,
    threads: usize,
    levels: String,
    fights: u32,
    max_rounds: u32,
    party: Option<String>,
    seed: Option<u64>,
    fight: Option<u64>,
    assume: Vec<String>,
    assume_reason: String,
    assumptions: Option<String>,
    lighting: LightingArg,
    spell: Vec<String>,
    out: Option<PathBuf>,
    output: Option<Output>,
}

fn batch_error(err: BatchError) -> CodedError {
    match &err {
        BatchError::Unresolved(ids) => {
            let (clauses, abilities): (Vec<&String>, Vec<&String>) = ids.iter().partition(|id| id.starts_with(batch::SPELL_PATH));
            let mut details = serde_json::json!({ "abilities": abilities });
            if !clauses.is_empty() {
                details["spell_clauses"] = serde_json::json!(clauses);
            }
            CodedError::new(ErrorCode::UnmodeledAbilityRefused, err.to_string()).with_details(details)
        }
        BatchError::Invalid(_) => CodedError::new(ErrorCode::InvalidArgument, err.to_string()),
        BatchError::NotFound(_) => CodedError::new(ErrorCode::NotFound, err.to_string()),
    }
}

fn load_party(name: &Option<String>) -> Result<(String, batch::Party), CodedError> {
    match name {
        None => Ok(("standard".to_string(), batch::standard_party().map_err(batch_error)?)),
        Some(name) => {
            let dir = paths::party_dirs(name, &cwd()?)?.into_iter().find(|d| d.is_dir()).ok_or_else(|| {
                CodedError::new(ErrorCode::NotFound, format!("party `{name}` not found in ./.bench/parties/ or ~/.bench/parties/"))
            })?;
            Ok((name.clone(), batch::load_party_dir(&dir).map_err(batch_error)?))
        }
    }
}

fn load_assumptions(args: &BatchArgs) -> Result<Vec<StandingAssumption>, CodedError> {
    let mut assumptions: Vec<StandingAssumption> = Vec::new();
    if let Some(file) = &args.assumptions {
        let text = std::fs::read_to_string(file)
            .map_err(|e| CodedError::new(ErrorCode::NotFound, format!("failed to read {file}: {e}")))?;
        let list: Vec<StandingAssumption> = serde_json::from_str(&text)
            .map_err(|e| CodedError::new(ErrorCode::InvalidJson, format!("{file} is not a list of {{path, value, reason}}: {e}")))?;
        assumptions.extend(list);
    }
    for item in &args.assume {
        let (path, value) = item.split_once('=').ok_or_else(|| {
            CodedError::new(ErrorCode::InvalidArgument, format!("`{item}` is not `path=value`"))
        })?;
        let value = serde_json::from_str(value).unwrap_or_else(|_| Value::String(value.to_string()));
        assumptions.push(StandingAssumption { path: path.to_string(), value, reason: args.assume_reason.clone() });
    }
    Ok(assumptions)
}

fn report_folder(args: &BatchArgs, name: &str) -> Result<PathBuf, CodedError> {
    match &args.out {
        Some(dir) => Ok(dir.clone()),
        None => {
            let output = match args.output {
                Some(Output::Home) => OutputTarget::Home,
                Some(Output::Workspace) => OutputTarget::Workspace,
                None => config()?.output,
            };
            Ok(paths::reports_dir(output, &cwd()?)?.join(name))
        }
    }
}

fn write_text(path: &std::path::Path, text: &str) -> Result<(), CodedError> {
    std::fs::write(path, text).map_err(|e| CodedError::new(ErrorCode::Internal, format!("cannot write {}: {e}", path.display())))
}

fn run_lift(args: BatchArgs) -> Result<String, CodedError> {
    let invalid = |m: String| CodedError::new(ErrorCode::InvalidArgument, m);
    if args.seed.is_some() {
        return Err(invalid("--seed has no effect with --test-spell: the panel's paired seeds are fixed (ADR 0007)".into()));
    }
    if args.levels != "1-20" {
        return Err(invalid("--levels has no effect with --test-spell: each row runs at its own party level".into()));
    }
    let spell_id = args.test_spell.clone().unwrap_or_default();
    let (party_name, party) = load_party(&args.party)?;
    let homebrew = bench_core::spell::load_homebrew(&args.spell).map_err(|e| CodedError::new(ErrorCode::InvalidArgument, e))?;
    let panel = match spell_panel::embedded() {
        Some(Ok(panel)) => panel,
        Some(Err(e)) => return Err(batch_error(e)),
        None => return Err(CodedError::new(ErrorCode::NotFound, "this build embeds no spell panel; generate one with `bench baseline panel`")),
    };
    let table = bench_core::spell_baseline::embedded().transpose().map_err(batch_error)?;
    let spec = spell_lift::LiftSpec {
        baseline: table.as_ref(),
        spell_id: spell_id.clone(),
        homebrew,
        party_name,
        party: &party,
        panel: &panel,
        fights: args.fights,
        max_rounds: args.max_rounds,
        assumptions: load_assumptions(&args)?,
        lighting: args.lighting.into(),
        threads: args.threads,
        invocation: Some(batch::Invocation {
            monster: String::new(),
            party: args.party.clone(),
            assumptions_file: args.assumptions.clone(),
            assume: args.assume.clone(),
            assume_reason: (args.assume_reason != DEFAULT_ASSUME_REASON).then(|| args.assume_reason.clone()),
            spells: args.spell.clone(),
        }),
        skip_levels: vec![],
    };
    if let Some(index) = args.fight {
        let (Some(row), Some(member)) = (args.row, &args.member) else {
            return Err(invalid("--fight with --test-spell needs --row <party level> and --member <fixture id>:single or :group".into()));
        };
        let (id, shape) = match member.rsplit_once(':') {
            Some((id, "single")) => (id, spell_panel::Shape::Single),
            Some((id, "group")) => (id, spell_panel::Shape::Group),
            _ => return Err(invalid(format!("`{member}` is not `<fixture id>:single` or `<fixture id>:group`"))),
        };
        let result = spell_lift::replay_fight(&spec, row, id, shape, index).map_err(batch_error)?;
        let mut out = serde_json::to_value(&result).unwrap_or_default();
        out["replay"] = spell_lift::replay_command(&spec, row, id, shape, index).into();
        out["log"] = result.log.unwrap_or_default().into();
        return ok(out);
    }
    let report = spell_lift::run(&spec, &|done, total, label| eprintln!("[{done}/{total}] {label}")).map_err(batch_error)?;
    let dir = report_folder(&args, &format!("{spell_id}-lift"))?;
    let logs_dir = dir.join("logs");
    std::fs::create_dir_all(&logs_dir)
        .map_err(|e| CodedError::new(ErrorCode::Internal, format!("cannot create {}: {e}", logs_dir.display())))?;
    let mut log_paths = Vec::new();
    for (file, text) in &report.logs {
        let path = logs_dir.join(file);
        write_text(&path, text)?;
        log_paths.push(path.display().to_string());
    }
    let mut out = serde_json::to_value(&report).unwrap_or_default();
    let report_path = dir.join("lift.json");
    write_text(&report_path, &serde_json::to_string_pretty(&out).unwrap_or_default())?;
    let text = spell_report::render_text(&report);
    let text_path = dir.join("report.txt");
    write_text(&text_path, &text)?;
    out["text"] = text.into();
    out["text_path"] = text_path.display().to_string().into();
    out["report_path"] = report_path.display().to_string().into();
    out["log_paths"] = log_paths.into();
    ok(out)
}

fn run_batch(args: BatchArgs) -> Result<String, CodedError> {
    if args.test_spell.is_some() {
        return run_lift(args);
    }
    let monster_arg = args.monster.clone().unwrap_or_default();
    if args.fight.is_some() && args.seed.is_none() {
        return Err(CodedError::new(ErrorCode::InvalidArgument, "--fight needs --seed"));
    }
    let monster = if std::path::Path::new(&monster_arg).is_file() || embedded::stat_block_json(&monster_arg).is_some() {
        read_stat_block(&monster_arg)?
    } else {
        return Err(CodedError::new(ErrorCode::NotFound, format!("`{monster_arg}` is neither a stat block file nor an SRD fixture id")));
    };
    let (party_name, party) = load_party(&args.party)?;
    let assumptions = load_assumptions(&args)?;
    let homebrew_spells =
        bench_core::spell::load_homebrew(&args.spell).map_err(|e| CodedError::new(ErrorCode::InvalidArgument, e))?;
    let spec = BatchSpec {
        monster,
        monster_copies: 1,
        party_name,
        party,
        levels: batch::parse_levels(&args.levels).map_err(batch_error)?,
        fights: args.fights,
        max_rounds: args.max_rounds,
        master_seed: args.seed.unwrap_or_else(rand::random),
        assumptions,
        lighting: args.lighting.into(),
        baseline: match baseline::embedded() {
            Some(Ok(b)) => Some(b),
            Some(Err(e)) => return Err(batch_error(e)),
            None => None,
        },
        invocation: Some(batch::Invocation {
            monster: monster_arg.clone(),
            party: args.party.clone(),
            assumptions_file: args.assumptions.clone(),
            assume: args.assume.clone(),
            assume_reason: (args.assume_reason != DEFAULT_ASSUME_REASON).then(|| args.assume_reason.clone()),
            spells: args.spell.clone(),
        }),
        homebrew_spells,
        pre_cast: None,
    };
    if let Some(index) = args.fight {
        let result = batch::replay_fight(&spec, index).map_err(batch_error)?;
        let mut out = serde_json::to_value(&result).unwrap_or_default();
        out["master_seed"] = spec.master_seed.into();
        out["replay"] = batch::replay_command(&spec, index).into();
        out["log"] = result.log.unwrap_or_default().into();
        return ok(out);
    }
    let report = batch::run(&spec).map_err(batch_error)?;
    let dir = report_folder(&args, &format!("{}-seed-{}", spec.monster.id, spec.master_seed))?;
    let logs_dir = dir.join("logs");
    std::fs::create_dir_all(&logs_dir)
        .map_err(|e| CodedError::new(ErrorCode::Internal, format!("cannot create {}: {e}", logs_dir.display())))?;
    let write = |path: &std::path::Path, text: &str| {
        std::fs::write(path, text).map_err(|e| CodedError::new(ErrorCode::Internal, format!("cannot write {}: {e}", path.display())))
    };
    let report_path = dir.join("report.html");
    write(&report_path, &report.html)?;
    let mut log_paths = Vec::new();
    for (file, text) in &report.logs {
        let path = logs_dir.join(file);
        write(&path, text)?;
        log_paths.push(path.display().to_string());
    }
    let mut out = serde_json::to_value(&report.summary).unwrap_or_default();
    out["report_path"] = report_path.display().to_string().into();
    out["log_paths"] = log_paths.into();
    ok(out)
}

fn run_fixture(action: FixtureAction) -> Result<String, CodedError> {
    match action {
        FixtureAction::List => {
            let rows = baseline::embedded_fixtures()
                .map_err(batch_error)?
                .into_iter()
                .map(|b| serde_json::json!({ "id": b.id, "name": b.name, "challenge_rating": b.challenge_rating }))
                .collect::<Vec<_>>();
            ok(serde_json::json!({ "count": rows.len(), "fixtures": rows }))
        }
        FixtureAction::Show { id } => {
            let text = embedded::fixture_json(&id)
                .ok_or_else(|| CodedError::new(ErrorCode::NotFound, format!("`{id}` is not an embedded fixture; try `bench fixture list`")))?;
            ok(serde_json::from_str::<Value>(text)
                .map_err(|e| CodedError::new(ErrorCode::Internal, format!("embedded fixture `{id}` is invalid: {e}")))?)
        }
    }
}

fn run_party(action: PartyAction) -> Result<String, CodedError> {
    let PartyAction::Show { level } = action;
    let party = batch::standard_party().map_err(batch_error)?;
    match level {
        Some(level) => {
            let members = party.get(&level).ok_or_else(|| CodedError::new(ErrorCode::NotFound, format!("no standard party members at level {level}")))?;
            ok(serde_json::json!({ "party": "standard", "level": level, "members": members }))
        }
        None => ok(serde_json::json!({ "party": "standard", "levels": party })),
    }
}

fn write_reference<T: Serialize>(out: &std::path::Path, value: &T, what: &str) -> Result<(), CodedError> {
    if let Some(dir) = out.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| CodedError::new(ErrorCode::Internal, format!("cannot create {}: {e}", dir.display())))?;
    }
    let text = serde_json::to_string_pretty(value).map_err(|e| CodedError::new(ErrorCode::Internal, format!("cannot serialize the {what}: {e}")))?;
    journal::write_atomic(out, (text + "\n").as_bytes()).map_err(|e| CodedError::new(ErrorCode::Internal, e.to_string()))
}

/// Four workers, or every core on a smaller machine.
fn default_threads() -> usize {
    std::thread::available_parallelism().map_or(1, usize::from).min(4)
}

/// The table already at `out`, whose current rows an incremental run keeps. `None` for a `--full` run or a first run.
fn read_prior<T: serde::de::DeserializeOwned>(out: &std::path::Path, what: &str, full: bool) -> Result<Option<T>, CodedError> {
    if full {
        return Ok(None);
    }
    let text = match std::fs::read_to_string(out) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(CodedError::new(ErrorCode::Internal, format!("cannot read the {what} {}: {e}; pass --full to ignore it", out.display()))),
    };
    serde_json::from_str(&text)
        .map(Some)
        .map_err(|e| CodedError::new(ErrorCode::InvalidArgument, format!("cannot reuse rows from the {what} {}: {e}; pass --full to regenerate it from scratch", out.display())))
}

fn regen_over<T>(full: bool, prior: Option<&T>) -> regen::Regen<'_, T> {
    if full { regen::Regen::full() } else { regen::Regen::incremental(prior) }
}

fn open_journal(out: &std::path::Path, digest: String, discard: bool) -> Result<Journal, CodedError> {
    let journal = Journal::open(out, digest, discard).map_err(batch_error)?;
    if journal.found() + journal.ignored() > 0 {
        eprintln!("journal {}: {} rows found, {} ignored", journal::journal_path(out).display(), journal.found(), journal.ignored());
    }
    Ok(journal)
}

/// Delete the journal once the table is renamed into place, and report what it saved.
fn finish_journal(journal: Journal) -> Result<Value, CodedError> {
    let (reused, ran) = journal.counts();
    eprintln!("{reused} rows reused from the journal, {ran} ran");
    journal.finish().map_err(|e| CodedError::new(ErrorCode::Internal, e.to_string()))?;
    Ok(serde_json::json!({ "reused": reused, "ran": ran }))
}

fn run_baseline(action: BaselineAction) -> Result<String, CodedError> {
    let party = batch::standard_party().map_err(batch_error)?;
    let current = baseline::fingerprints_for(&party, &Default::default());
    match action {
        BaselineAction::Status { spells, tables } => {
            let tables = tables.as_deref();
            let spell_baseline = spells.then(|| spell_baseline_status(&party, tables)).transpose()?;
            let panel = match table_source("spell-panel.json", tables, spell_panel::embedded) {
                None => PanelStatus { reasons: vec!["no spell panel was embedded at build time".into()], ..PanelStatus::default() },
                Some(loaded) => {
                    let loaded = loaded.map_err(batch_error)?;
                    let mut reasons = loaded.stale_reasons(&current);
                    reasons.extend(spell_baseline::stale_panel_levels(&loaded, &party).map_err(batch_error)?.into_iter().map(|(level, why)| format!("party level {level}: {why}")));
                    PanelStatus {
                        embedded: true,
                        current: reasons.is_empty(),
                        reasons,
                        fingerprint: Some(loaded.fingerprint),
                        levels: Some(loaded.levels.iter().map(|l| l.party_level).collect()),
                    }
                }
            };
            let Some(loaded) = table_source("curve.json", tables, baseline::embedded) else {
                let status = CurveStatus { reasons: vec!["no baseline was embedded at build time".into()], spell_panel: panel, spell_baseline, ..CurveStatus::default() };
                return ok(to_value(&status)?);
            };
            let loaded = loaded.map_err(batch_error)?;
            let now = baseline::current_curve();
            let rows = loaded.row_status(now, None);
            let status = CurveStatus {
                embedded: true,
                current: rows.stale.is_empty(),
                reasons: rows.summary("committed").into_iter().collect(),
                fights_per_cell: Some(loaded.fights_per_cell),
                fixtures: Some(loaded.fixtures.len()),
                excluded: Some(&loaded.excluded),
                cells: Some(loaded.cells.len()),
                rows: Some(RowCounts { total: rows.total, stale: rows.stale.len() }),
                stale_rows: &rows.stale,
                committed: Some(&loaded.inputs),
                computed_now: Some(now.inputs()),
                spell_panel: panel,
                spell_baseline,
            };
            ok(to_value(&status)?)
        }
        BaselineAction::Verify(args) => verify::run(args),
        BaselineAction::StampCurve { old_effects, curve, adopted_from, engine_version, rules_epoch } => stamp_curve(&party, &old_effects, &curve, &adopted_from, &engine_version, rules_epoch),
        BaselineAction::Panel { out, fights, seed, threads, full, discard_journal, allow_debug } => {
            let out = checkout_default(out, "spell-panel.json")?;
            refuse_debug_build(allow_debug, fights)?;
            let spec = spell_panel::GenerateSpec {
                fixtures: baseline::embedded_fixtures().map_err(batch_error)?,
                party_name: "standard".into(),
                party: &party,
                levels: spell_panel::PANEL_LEVELS.to_vec(),
                base_seed: seed,
                fights,
                max_rounds: batch::DEFAULT_MAX_ROUNDS,
                threads,
            };
            let journal = open_journal(&out, spec.journal_digest(), discard_journal)?;
            let prior = read_prior::<spell_panel::SpellPanel>(&out, "spell panel", full)?;
            let regen = regen_over(full, prior.as_ref());
            let generated = spell_panel::generate_journaled(&spec, &regen, &|done, total, label| progress_line(done, total, label), Some(&journal)).map_err(batch_error)?;
            eprintln!("{}", generated.summary("spell panel"));
            let (reused_rows, ran_rows) = (generated.reused, generated.ran);
            let panel = generated.table;
            write_reference(&out, &panel, "spell panel")?;
            let journal = finish_journal(journal)?;
            let count = |f: fn(&spell_panel::PanelLevel) -> usize| panel.levels.iter().map(f).collect::<Vec<_>>();
            ok(serde_json::json!({
                "path": out.display().to_string(),
                "fingerprint": panel.fingerprint,
                "levels": panel.levels.iter().map(|l| l.party_level).collect::<Vec<_>>(),
                "single": count(|l| l.single.len()),
                "group": count(|l| l.group.len()),
                "no_spellcasting_fixture": panel.levels.iter().filter(|l| l.spellcasting_fixture.is_none()).map(|l| l.party_level).collect::<Vec<_>>(),
                "excluded": panel.excluded,
                "inputs": panel.inputs,
                "journal": journal,
                "committed": { "reused": reused_rows, "ran": ran_rows },
            }))
        }
        BaselineAction::Generate { out, spells: true, panel, fights, seed, threads, full, discard_journal, allow_debug } => {
            if seed.is_some() {
                return Err(CodedError::new(ErrorCode::InvalidArgument, "--seed has no effect with --spells: the panel's seeds are fixed"));
            }
            let out = checkout_default(out, "spell-lift.json")?;
            let panel = read_panel(&checkout_default(panel, "spell-panel.json")?)?;
            refuse_debug_build(allow_debug, fights)?;
            let spec = spell_baseline::GenerateSpec {
                party_name: "standard".into(),
                party: &party,
                panel: &panel,
                fights,
                max_rounds: batch::DEFAULT_MAX_ROUNDS,
                threads,
                only: vec![],
            };
            let journal = open_journal(&out, spec.journal_digest().map_err(batch_error)?, discard_journal)?;
            let prior = read_prior::<spell_baseline::SpellBaseline>(&out, "spell baseline", full)?;
            let regen = regen_over(full, prior.as_ref());
            let generated = spell_baseline::generate_journaled(&spec, &regen, &|done, total, id| progress_line(done, total, id), Some(&journal)).map_err(batch_error)?;
            eprintln!("{}", generated.summary("spell baseline"));
            let (reused_rows, ran_rows) = (generated.reused, generated.ran);
            let table = generated.table;
            write_reference(&out, &table, "spell baseline")?;
            let journal = finish_journal(journal)?;
            let rows = |status: spell_lift::RowStatus| table.spells.iter().flat_map(|s| &s.rows).filter(|r| r.status == status).count();
            ok(serde_json::json!({
                "path": out.display().to_string(),
                "spells": table.spells.len(),
                "rows": table.spells.iter().map(|s| s.rows.len()).sum::<usize>(),
                "measured": rows(spell_lift::RowStatus::Measured),
                "never_cast": rows(spell_lift::RowStatus::NeverCast),
                "not_measured": rows(spell_lift::RowStatus::NotMeasured),
                "left_out_panel_levels": table.left_out,
                "journal": journal,
                "committed": { "reused": reused_rows, "ran": ran_rows },
            }))
        }
        BaselineAction::Generate { out, spells: false, panel: None, fights, seed, threads, full, discard_journal, allow_debug } => {
            let out = checkout_default(out, "curve.json")?;
            refuse_debug_build(allow_debug, fights)?;
            let spec = baseline::GenerateSpec {
                fixtures: baseline::embedded_fixtures().map_err(batch_error)?,
                party_name: "standard".into(),
                party: &party,
                base_seed: seed.unwrap_or(baseline::DEFAULT_BASE_SEED),
                fights,
                max_rounds: batch::DEFAULT_MAX_ROUNDS,
                threads,
            };
            let journal = open_journal(&out, spec.journal_digest(), discard_journal)?;
            let prior = read_prior::<baseline::Baseline>(&out, "curve", full)?;
            let regen = regen_over(full, prior.as_ref());
            let generated = baseline::generate_journaled(&spec, &regen, &|done, total, id| progress_line(done, total, id), Some(&journal)).map_err(batch_error)?;
            eprintln!("{}", generated.summary("curve"));
            let (reused_rows, ran_rows) = (generated.reused, generated.ran);
            let curve = generated.table;
            write_reference(&out, &curve, "curve")?;
            let journal = finish_journal(journal)?;
            ok(serde_json::json!({
                "path": out.display().to_string(),
                "fixtures": curve.fixtures.len(),
                "excluded": curve.excluded,
                "cells": curve.cells.len(),
                "thin_cells": curve.cells.iter().filter(|c| c.thin).count(),
                "inputs": curve.inputs,
                "journal": journal,
                "committed": { "reused": reused_rows, "ran": ran_rows },
            }))
        }
        BaselineAction::Generate { spells: false, panel: Some(_), .. } => {
            Err(CodedError::new(ErrorCode::InvalidArgument, "--panel has no effect without --spells: the curve does not read the spell panel"))
        }
        BaselineAction::StampSpells { panel, lift, because, panel_file, lift_file } => {
            let lines = spell_baseline::stamp_files(&panel_file, &lift_file, panel, &lift, &because, &party).map_err(batch_error)?;
            Ok(lines.join("\n"))
        }
    }
}

/// Fights at or below this count run in a debug build without `--allow-debug`.
const DEBUG_FIGHTS_LIMIT: u32 = 5;

/// Refuses a generator run in a debug build that would take hours: more than [`DEBUG_FIGHTS_LIMIT`] fights without `allow_debug`.
/// Every generator calls this before it starts fighting.
fn refuse_debug_build(allow_debug: bool, fights: u32) -> Result<(), CodedError> {
    if !cfg!(debug_assertions) || allow_debug || fights <= DEBUG_FIGHTS_LIMIT {
        return Ok(());
    }
    Err(CodedError::new(
        ErrorCode::InvalidArgument,
        format!("this is a debug build, about 9x slower than release: start the run with scripts/regen.sh, or use target/release/bench; pass --allow-debug or --fights {DEBUG_FIGHTS_LIMIT} or fewer to run it anyway"),
    ))
}

/// One progress line on stderr, led by the UTC time so a log shows how long each step took.
fn progress_line(done: usize, total: usize, label: &str) {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (days, rem) = ((secs / 86_400) as i64, secs % 86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    eprintln!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z [{done}/{total}] {label}", rem / 3_600, rem % 3_600 / 60, rem % 60);
}

/// `given`, or `data/baseline/<file>` in the checkout the current directory is in. Outside a checkout it
/// is an error that names the path it looked for, so a generator never writes `data/baseline/` into an unrelated folder.
fn checkout_default(given: Option<PathBuf>, file: &str) -> Result<PathBuf, CodedError> {
    if let Some(path) = given {
        return Ok(path);
    }
    let cwd = std::env::current_dir().map_err(|e| CodedError::new(ErrorCode::Internal, format!("cannot read the current directory: {e}")))?;
    let found = cwd.ancestors().map(|dir| dir.join("data/baseline")).find(|dir| dir.is_dir());
    match found {
        Some(dir) => Ok(dir.join(file)),
        None => Err(CodedError::new(
            ErrorCode::NotFound,
            format!("not inside a homebrew-bench checkout: expected {}; pass an explicit path or run from the checkout", cwd.join("data/baseline").join(file).display()),
        )),
    }
}

fn read_panel(path: &std::path::Path) -> Result<spell_panel::SpellPanel, CodedError> {
    let text = std::fs::read_to_string(path).map_err(|e| {
        let code = if e.kind() == std::io::ErrorKind::NotFound { ErrorCode::NotFound } else { ErrorCode::Internal };
        CodedError::new(code, format!("cannot read the spell panel {}: {e}; generate one with `bench baseline panel`", path.display()))
    })?;
    serde_json::from_str(&text).map_err(|e| CodedError::new(ErrorCode::InvalidArgument, format!("spell panel {} is invalid: {e}", path.display())))
}

/// One committed table: `file` in `tables` when given, otherwise the copy embedded in this binary.
fn table_source<T: serde::de::DeserializeOwned>(
    file: &str,
    tables: Option<&std::path::Path>,
    embedded: fn() -> Option<Result<T, BatchError>>,
) -> Option<Result<T, BatchError>> {
    let Some(dir) = tables else { return embedded() };
    let path = dir.join(file);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) => return Some(Err(BatchError::Invalid(format!("cannot read {}: {e}", path.display())))),
    };
    Some(serde_json::from_str(&text).map_err(|e| BatchError::Invalid(format!("{} is invalid: {e}", path.display()))))
}

/// The spell lift table, row by row, against the inputs this binary would generate each row from now.
fn spell_baseline_status(party: &batch::Party, tables: Option<&std::path::Path>) -> Result<SpellStatus, CodedError> {
    let Some(panel) = table_source("spell-panel.json", tables, spell_panel::embedded) else {
        return Ok(SpellStatus {
            reasons: vec!["no spell panel was embedded at build time, so there is nothing to compute the spell baseline from".into()],
            ..SpellStatus::default()
        });
    };
    let panel = panel.map_err(batch_error)?;
    let Some(table) = table_source("spell-lift.json", tables, spell_baseline::embedded) else {
        return Ok(SpellStatus { reasons: vec!["no spell baseline was embedded at build time".into()], ..SpellStatus::default() });
    };
    let table = table.map_err(batch_error)?;
    let rows = spell_baseline::table_status(&table, party, &panel).map_err(batch_error)?;
    Ok(SpellStatus {
        embedded: true,
        current: rows.stale.is_empty(),
        reasons: rows.summary("committed").into_iter().collect(),
        fights_per_member: Some(table.fights_per_member),
        spells: Some(table.spells.len()),
        rows: Some(RowCounts { total: rows.total, stale: rows.stale.len() }),
        stale_rows: rows.stale,
    })
}

fn to_value(status: &impl Serialize) -> Result<Value, CodedError> {
    serde_json::to_value(status).map_err(|e| CodedError::new(ErrorCode::Internal, format!("cannot serialize the status: {e}")))
}

#[derive(Default, Serialize)]
struct PanelStatus {
    embedded: bool,
    current: bool,
    reasons: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fingerprint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    levels: Option<Vec<u8>>,
}

#[derive(Default, Serialize)]
struct SpellStatus {
    embedded: bool,
    current: bool,
    reasons: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fights_per_member: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    spells: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rows: Option<RowCounts>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    stale_rows: Vec<spell_baseline::StaleSpellRow>,
}

#[derive(Serialize)]
struct RowCounts {
    total: usize,
    stale: usize,
}

/// `bench baseline status`: the curve row by row, the spell panel and spell table by file.
#[derive(Default, Serialize)]
struct CurveStatus<'a> {
    embedded: bool,
    current: bool,
    reasons: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fights_per_cell: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fixtures: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    excluded: Option<&'a [baseline::Excluded]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cells: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rows: Option<RowCounts>,
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    stale_rows: &'a [baseline::StaleRow],
    #[serde(skip_serializing_if = "Option::is_none")]
    committed: Option<&'a baseline::CurveInputs>,
    #[serde(skip_serializing_if = "Option::is_none")]
    computed_now: Option<&'a baseline::CurveInputs>,
    spell_panel: PanelStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    spell_baseline: Option<SpellStatus>,
}

/// Adopt a legacy curve under the row fingerprints (ADR 0033, scope change). A row is adopted only when
/// the effects entries it can reach are the same under the old effects file and the current one.
fn stamp_curve(party: &batch::Party, old_effects: &std::path::Path, curve: &std::path::Path, adopted_from: &str, engine_version: &str, rules_epoch: u32) -> Result<String, CodedError> {
    let internal = |what: String| CodedError::new(ErrorCode::Internal, what);
    let read = |path: &std::path::Path| -> Result<Value, CodedError> {
        let text = std::fs::read_to_string(path).map_err(|e| internal(format!("cannot read {}: {e}", path.display())))?;
        serde_json::from_str(&text).map_err(|e| internal(format!("{} is not json: {e}", path.display())))
    };
    let old_spells: Vec<SpellEffect> = read(old_effects)?
        .as_object()
        .ok_or_else(|| internal("the old effects file is not an object".into()))?
        .iter()
        .map(|(id, entry)| SpellEffect::parse(entry.clone()).map_err(|e| internal(format!("old spell {id}: {e}"))))
        .collect::<Result<_, _>>()?;
    let mut legacy = read(curve)?;
    let fixtures = baseline::embedded_fixtures().map_err(batch_error)?;
    let constants = Default::default();
    let base_seed = legacy["base_seed"].as_u64().ok_or_else(|| internal("the curve has no base_seed".into()))?;
    let fights = legacy["fights_per_cell"].as_u64().ok_or_else(|| internal("the curve has no fights_per_cell".into()))? as u32;
    let max_rounds = legacy["max_rounds"].as_u64().ok_or_else(|| internal("the curve has no max_rounds".into()))? as u32;
    let current_spells = baseline::embedded_spells();
    let now = baseline::CurveNow::new(&fixtures, party, &current_spells, &constants, base_seed, fights, max_rounds);
    let before = baseline::CurveNow::at_epoch(rules_epoch, &fixtures, party, &old_spells, &constants, base_seed, fights, max_rounds);
    let by_id: std::collections::BTreeMap<&str, &StatBlock> = fixtures.iter().map(|b| (b.id.as_str(), b)).collect();
    let mut exposed = Vec::new();
    for row in legacy["fixtures"].as_array_mut().ok_or_else(|| internal("the curve has no fixtures".into()))? {
        let id = row["id"].as_str().ok_or_else(|| internal("a curve row has no id".into()))?.to_string();
        let block = by_id.get(id.as_str()).ok_or_else(|| internal(format!("fixture `{id}` is no longer embedded; regenerate it")))?;
        row["fixture"] = Value::String(baseline::hash_json(block));
        for cell in row["cells"].as_array_mut().ok_or_else(|| internal(format!("row `{id}` has no cells")))? {
            let level = cell["level"].as_u64().ok_or_else(|| internal(format!("a cell of `{id}` has no level")))? as u8;
            let (then, current) = (before.fingerprint(&id, level).map_err(batch_error)?, now.fingerprint(&id, level).map_err(batch_error)?);
            if then != current {
                exposed.push(format!("{id} level {level}"));
            }
            cell["fingerprint"] = Value::String(current);
            cell["provenance"] = Value::String("adopted".into());
            cell["inputs"] = serde_json::to_value(now.cell_inputs(level)).map_err(|e| internal(e.to_string()))?;
        }
    }
    if !exposed.is_empty() {
        return Err(internal(format!("{} rows are exposed to a change since the curve was fought and must be regenerated, not adopted: {}{}", exposed.len(), exposed.iter().take(10).cloned().collect::<Vec<_>>().join(", "), if exposed.len() > 10 { ", and others" } else { "" })));
    }
    let inputs = baseline::CurveInputs { engine_version: engine_version.into(), adopted_from: Some(adopted_from.into()), ..now.inputs().clone() };
    let fixtures: Vec<baseline::FixtureRow> = serde_json::from_value(legacy["fixtures"].take()).map_err(|e| internal(format!("the stamped rows do not parse: {e}")))?;
    let excluded = serde_json::from_value(legacy["excluded"].take()).map_err(|e| internal(format!("excluded does not parse: {e}")))?;
    let party_name = legacy["party"].as_str().unwrap_or("standard").to_string();
    let stamped = baseline::Baseline::assemble(base_seed, fights, max_rounds, party_name, inputs, excluded, fixtures);
    let unchanged = serde_json::to_value(&stamped.cells).ok() == Some(legacy["cells"].take());
    if !unchanged {
        return Err(internal("the pooled cells rebuilt from the rows differ from the legacy file's; nothing written".into()));
    }
    write_reference(curve, &stamped, "curve")?;
    ok(serde_json::json!({ "path": curve.display().to_string(), "rows": stamped.fixtures.iter().map(|f| f.cells.len()).sum::<usize>(), "adopted": stamped.fixtures.len() }))
}

fn run_schema(action: SchemaAction) -> Result<String, CodedError> {
    let data: Value = match action {
        SchemaAction::Monster => {
            let schema = schema_json::<StatBlock>()
                .map_err(|e| CodedError::new(ErrorCode::Internal, format!("failed to generate monster schema: {e:#}")))?;
            serde_json::from_str(&schema)
                .map_err(|e| CodedError::new(ErrorCode::Internal, format!("generated schema is not valid json: {e}")))?
        }
        SchemaAction::Spell => {
            let schema = schema_json::<SpellEffect>()
                .map_err(|e| CodedError::new(ErrorCode::Internal, format!("failed to generate spell schema: {e:#}")))?;
            serde_json::from_str(&schema)
                .map_err(|e| CodedError::new(ErrorCode::Internal, format!("generated schema is not valid json: {e}")))?
        }
        SchemaAction::Validate { path, spell } => {
            let block = read_stat_block(&path)?;
            let homebrew = bench_core::spell::load_homebrew(&spell)
                .map_err(|e| CodedError::new(ErrorCode::InvalidArgument, e))?;
            let book = bench_core::spell::SpellBook::new(&homebrew)
                .map_err(|e| CodedError::new(ErrorCode::Internal, e.to_string()))?;
            bench_core::stat_block::check_block_casts(&block, &book)
                .map_err(|e| CodedError::new(ErrorCode::SchemaValidationFailed, format!("{path}: {e}")))?;
            let text = match std::fs::read_to_string(&path) {
                Ok(text) => Some(text),
                Err(_) => embedded::stat_block_json(&path).map(str::to_string),
            };
            let value: Value = text.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
            let mut warnings = bench_core::stat_block::bearer_warnings(&value);
            warnings.extend(bench_core::engine::missing_spells(&block, &book).into_iter().map(|id| {
                format!("Spell `{id}` is in neither the SRD nor a --spell file, so a cast of it is an unmodeled ability.")
            }));
            if warnings.is_empty() {
                serde_json::json!({"valid": true, "path": path})
            } else {
                serde_json::json!({"valid": true, "path": path, "warnings": warnings})
            }
        }
    };
    ok(data)
}

/// Machine-readable catalog built from the clap definitions, so it cannot
/// drift from the commands the binary accepts.
fn command_catalog() -> Value {
    fn describe(cmd: &clap::Command) -> Value {
        let args: Vec<Value> = cmd
            .get_arguments()
            .filter(|a| !a.is_hide_set() && !matches!(a.get_id().as_str(), "help" | "version"))
            .map(|a| {
                serde_json::json!({
                    "name": a.get_long().map(|l| format!("--{l}")).unwrap_or_else(|| a.get_id().to_string()),
                    "positional": a.is_positional(),
                    "required": a.is_required_set(),
                    "multiple": a.get_num_args().is_some_and(|n| n.max_values() > 1),
                    "flag": !a.get_action().takes_values(),
                    "values": if a.get_action().takes_values() {
                        a.get_possible_values().iter().map(|v| v.get_name().to_string()).collect::<Vec<_>>()
                    } else {
                        vec![]
                    },
                    "description": a.get_help().map(|h| h.to_string()),
                })
            })
            .collect();
        let mut out = serde_json::json!({
            "name": cmd.get_name(),
            "description": cmd.get_about().map(|h| h.to_string()),
            "args": args,
        });
        let subs: Vec<Value> = cmd.get_subcommands().map(describe).collect();
        if !subs.is_empty() {
            out["subcommands"] = Value::Array(subs);
        }
        out
    }
    let cli = Cli::command();
    serde_json::json!({
        "engine_version": ENGINE_VERSION,
        "commands": cli.get_subcommands().map(describe).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_debug_build_refuses_more_than_five_fights_unless_allowed() {
        assert!(refuse_debug_build(true, batch::DEFAULT_FIGHTS).is_ok());
        assert!(refuse_debug_build(false, DEBUG_FIGHTS_LIMIT).is_ok());
        assert_eq!(refuse_debug_build(false, DEBUG_FIGHTS_LIMIT + 1).is_err(), cfg!(debug_assertions));
    }
}
