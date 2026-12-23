//! Loadable AbilitySpec IR (AHLP-105).
//!
//! Closed serde surface for card abilities: hook `(flow_id, slot)`, condition
//! predicates, Eff leaves, limits. Rejects sugar triggers and unknown fields.
//! See Project docs `fp-ability-ir-schema.md`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Catalog flow id (non-empty after validate).
pub type FlowId = String;

/// Stable ability id on a definition (e.g. `reaction:0`).
pub type AbilityId = String;

/// Ability shape — closed.
///
/// All card descriptive text is an ability (including play text). [`AbilityKind`]
/// is initiation/window routing among equal kinds; play is not a non-ability
/// channel. Prefer rules terms for kind literals; invent short stable English
/// snake_case names only when rules text has none (document in schema §2.0).
/// Event limbo shell is kind-driven policy, not a second IR shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AbilityKind {
    Reaction,
    Forced,
    /// `[free]` (ArkhamDB text often marks `[fast]`); aligns with reaction/action short names.
    Free,
    Action,
    /// Play-text ability (`PLAY_CARD` initiation); one kind among equals.
    Play,
    Constant,
    Revelation,
    /// Skill card committed effect (e.g. *If this test is successful…* at ST.7).
    Skill,
    /// Printed keyword ability (e.g. `Uses (N ammo/charges/supplies/secrets)`).
    Keyword,
}

/// Bold action designator on an ability (`Fight.` / `Evade.` / …) — ability **attribute**.
/// Does **not** by itself enqueue `seq.action.*`; effects carry the settlement flow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionTypeIr {
    Fight,
    Evade,
    Investigate,
    Move,
    Engage,
    Parley,
    Resign,
}

/// L0 subscription slot — listenable position **or** skill-test brick.
///
/// Envelope slots write only the three listenable positions:
/// `simultaneous` / `resolve` / `after`. Original timing words live in
/// [`AbilityHookIr::timing_word`]. ST.6 uses Grimoire *Determine*
/// (`ST_6_DETERMINE`). Legacy runtime string `ST_6_RESOLVE_RESULT` is **not**
/// accepted here.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HookSlot {
    #[serde(
        rename = "simultaneous",
        alias = "同时",
        alias = "WHEN",
        alias = "when",
        alias = "When",
        alias = "WOULD",
        alias = "would",
        alias = "Would",
        alias = "IF",
        alias = "if",
        alias = "If",
        alias = "AT",
        alias = "at",
        alias = "At",
        alias = "whenever"
    )]
    Simultaneous,
    #[serde(rename = "resolve", alias = "RESOLVE", alias = "Resolve", alias = "结算")]
    Resolve,
    #[serde(rename = "after", alias = "AFTER", alias = "After", alias = "后")]
    After,
    #[serde(rename = "ST_1_BEGIN")]
    St1Begin,
    #[serde(rename = "ST_2_COMMIT")]
    St2Commit,
    #[serde(rename = "ST_3_REVEAL")]
    St3Reveal,
    #[serde(rename = "ST_4_SYMBOL")]
    St4Symbol,
    #[serde(rename = "ST_5_CALCULATE")]
    St5Calculate,
    #[serde(rename = "ST_6_DETERMINE")]
    St6Determine,
    #[serde(rename = "ST_7_APPLY")]
    St7Apply,
    #[serde(rename = "ST_8_END")]
    St8End,
}

impl HookSlot {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Simultaneous => "simultaneous",
            Self::Resolve => "resolve",
            Self::After => "after",
            Self::St1Begin => "ST_1_BEGIN",
            Self::St2Commit => "ST_2_COMMIT",
            Self::St3Reveal => "ST_3_REVEAL",
            Self::St4Symbol => "ST_4_SYMBOL",
            Self::St5Calculate => "ST_5_CALCULATE",
            Self::St6Determine => "ST_6_DETERMINE",
            Self::St7Apply => "ST_7_APPLY",
            Self::St8End => "ST_8_END",
        }
    }

    /// Map to current `skill_test::StStep` wire name when this is an ST brick.
    ///
    /// Note: ST.6 IR `ST_6_DETERMINE` maps to legacy runtime `ST_6_RESOLVE_RESULT`
    /// until the engine renames the step.
    pub fn to_st_step_runtime_str(self) -> Option<&'static str> {
        use crate::skill_test::StStep;
        let step = match self {
            Self::St1Begin => StStep::St1Begin,
            Self::St2Commit => StStep::St2Commit,
            Self::St3Reveal => StStep::St3Reveal,
            Self::St4Symbol => StStep::St4Symbol,
            Self::St5Calculate => StStep::St5Calculate,
            Self::St6Determine => StStep::St6ResolveResult,
            Self::St7Apply => StStep::St7Apply,
            Self::St8End => StStep::St8End,
            _ => return None,
        };
        Some(step.as_str())
    }

    /// 同时 / 结算 / 后。ST 砖不是信封可听位置。
    pub fn to_timing_slot(self) -> Option<crate::seq::TimingSlot> {
        use crate::seq::TimingSlot;
        Some(match self {
            Self::Simultaneous => TimingSlot::When,
            Self::Resolve => TimingSlot::Resolve,
            Self::After => TimingSlot::After,
            _ => return None,
        })
    }

    /// 兼容旧名：WOULD 不再表示改写头。
    pub fn is_rewrite_head(self) -> bool {
        false
    }
}

/// 原时点用语（15b）。翻译保留原词，不写进 `slot`。
pub fn canonical_timing_word(raw: &str) -> Option<String> {
    let text = raw.trim();
    if text.is_empty() {
        return None;
    }
    let lower = text.to_ascii_lowercase();
    if lower.starts_with("the first time") || lower.starts_with("first time") {
        return Some("the first time".into());
    }
    if lower == "if" || lower.starts_with("if ") {
        return Some("if".into());
    }
    if lower.contains("would") {
        return Some("would".into());
    }
    if lower.starts_with("whenever") || lower.starts_with("when") || lower == "when" {
        return Some("when".into());
    }
    if lower == "at" || lower.starts_with("at ") {
        return Some("at".into());
    }
    if lower.starts_with("after") {
        return Some("after".into());
    }
    match lower.as_str() {
        "would" | "when" | "if" | "at" | "after" | "the first time" => Some(lower),
        _ => None,
    }
}

fn listen_slot_for_word(word: &str) -> HookSlot {
    match word {
        "after" => HookSlot::After,
        _ => HookSlot::Simultaneous,
    }
}

fn legacy_word_from_slot_literal(raw: &str) -> Option<String> {
    canonical_timing_word(raw)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AbilityHookIrWire {
    flow_id: FlowId,
    slot: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    timing_word: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AbilityHookIr {
    pub flow_id: FlowId,
    pub slot: HookSlot,
    pub timing_word: Option<String>,
}

impl AbilityHookIr {
    pub fn timing_word_enum(&self) -> Option<crate::seq::TimingWord> {
        use crate::seq::TimingWord;
        match self.timing_word.as_deref() {
            Some("would") => Some(TimingWord::Would),
            Some("when") | Some("the first time") => Some(TimingWord::When),
            Some("if") => Some(TimingWord::If),
            Some("at") => Some(TimingWord::At),
            Some("after") => Some(TimingWord::After),
            _ => None,
        }
    }
}

impl Serialize for AbilityHookIr {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        AbilityHookIrWire {
            flow_id: self.flow_id.clone(),
            slot: self.slot.as_str().to_string(),
            timing_word: self.timing_word.clone(),
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for AbilityHookIr {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let wire = AbilityHookIrWire::deserialize(deserializer)?;
        let slot = parse_hook_slot(&wire.slot).map_err(serde::de::Error::custom)?;
        let mut timing_word = wire
            .timing_word
            .as_deref()
            .and_then(canonical_timing_word);
        if timing_word.is_none() {
            timing_word = legacy_word_from_slot_literal(&wire.slot);
        }
        let slot = match (slot, timing_word.as_deref()) {
            (HookSlot::Simultaneous | HookSlot::After, Some(word)) => listen_slot_for_word(word),
            (other, _) => other,
        };
        if matches!(slot, HookSlot::Resolve) {
            timing_word = None;
        }
        Ok(Self {
            flow_id: wire.flow_id,
            slot,
            timing_word,
        })
    }
}

fn parse_hook_slot(raw: &str) -> Result<HookSlot, String> {
    let text = raw.trim();
    if let Some(word) = canonical_timing_word(text) {
        return Ok(listen_slot_for_word(&word));
    }
    match text {
        "simultaneous" | "同时" | "WHEN" | "when" | "When" | "WOULD" | "would" | "IF" | "if"
        | "AT" | "at" | "whenever" => Ok(HookSlot::Simultaneous),
        "resolve" | "RESOLVE" | "Resolve" | "结算" => Ok(HookSlot::Resolve),
        "after" | "AFTER" | "After" | "后" => Ok(HookSlot::After),
        "ST_1_BEGIN" => Ok(HookSlot::St1Begin),
        "ST_2_COMMIT" => Ok(HookSlot::St2Commit),
        "ST_3_REVEAL" => Ok(HookSlot::St3Reveal),
        "ST_4_SYMBOL" => Ok(HookSlot::St4Symbol),
        "ST_5_CALCULATE" => Ok(HookSlot::St5Calculate),
        "ST_6_DETERMINE" => Ok(HookSlot::St6Determine),
        "ST_7_APPLY" => Ok(HookSlot::St7Apply),
        "ST_8_END" => Ok(HookSlot::St8End),
        other => Err(format!("unknown hook.slot {other}")),
    }
}

/// Skill-test kind for occasion predicates — not an action shell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TestKind {
    Investigation,
    Attack,
    EvasionAttempt,
}

/// Closed condition tree (L3).
///
/// **Layering** (aligned with world + named-seq frames):
/// - [`Cond`] / [`CondTagged`]: combinators + **relation** atoms (`eq` / `cmp` / …)
/// - [`Val`]: read-heads / projections only (`step` / `ref` / `proj` / `location_of` / …)
///
/// Do **not** add English-phrase bools (`destination_is_controller_location`, …).
/// Cardtype / clues / zones are [`Val`] projections compared via [`CondTagged::Eq`]
/// / [`CondTagged::Cmp`] — never peer “CardType” Cond atoms.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Cond {
    /// Explicit combinators / relation atoms / skill-test tags.
    Tagged(CondTagged),
    /// Flat skill-test sugar only: `{ "success": true, "test_kind": "investigation" }`.
    Flat(CondFlat),
}

/// Skill-test flat sugar — **only** these fields. Phrase filters belong in tagged `eq`/`cmp`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CondFlat {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub success: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub test_kind: Option<TestKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fail_by_at_least: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub succeed_by_at_least: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performing_is: Option<EntityRef>,
}

/// Ability / test role referent (world seat / source card / performer / turn owner / triggerer).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityRef {
    Controller,
    Source,
    Performing,
    /// Framework turn owner (`active_investigator_id`) — *during your turn*.
    ActiveInvestigator,
    /// Investigator who **triggered** this ability (Activate / reaction / Forced / free / …).
    /// Location / scenario-card *you* — **not** [`Self::Controller`] (no controller) and **not**
    /// generically [`Self::ActiveInvestigator`] (only when they coincide).
    Triggerer,
}

/// Fields on the current hooked named-seq / effect frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepField {
    /// Moved / acted-on **entity** id (investigator card, enemy, attachment, …).
    /// On `seq.effect.move`, pair with [`Self::SubjectKind`] — do **not** infer kind via
    /// [`ProjField::CardType`] (printed type ≠ MoveFlow participant class).
    Subject,
    /// MoveFlow participant class on `seq.effect.move`:
    /// `investigator` | `enemy` | `attachment` | `marker`.
    /// Closed set matches `MoveFlow.SUBJECT_*`. **Not** printed [`ProjField::CardType`].
    SubjectKind,
    Destination,
    Origin,
    Target,
    AttackKind,
    Location,
    /// Absolute fail-by margin on the hooked skill-test frame (ST.6+).
    /// Meaningful when derived from numeric compare or auto_fail (skill treated as 0).
    /// Outcome-only rewrite of success/fail (skill unchanged) → fail_by is meaningless.
    /// When meaningful: ≥ 0 (success → 0). No IR floor field.
    FailBy,
    /// Absolute succeed-by margin on the hooked skill-test frame (ST.6+).
    /// Dual of fail_by; likewise meaningless under outcome-only rewrite.
    /// World field alignment pending.
    SucceedBy,
    /// Card that caused the damage/effect leading to this defeat frame (`seq.enemy.defeat`).
    /// General provenance — for *attacking enemy* on damage hooks prefer
    /// [`Val::Causing`] `{ causing: { land: { flow_id: seq.enemy.attack }, step: subject } }`.
    CauseSource,
    /// Typed causing named-flow id for the current effect frame, resolved by **multi-hop**
    /// nest / `provenance_flow_id` ancestry walk (same discipline as [`Self::CauseSource`]).
    /// Skip pure effect leaves (`seq.effect.deal` / …); land on the occasion
    /// envelope (e.g. `seq.enemy.attack`). Guard Dog: damage WHEN under enemy attack.
    CausingFlow,
    /// Affliction **leg recipients** on the current damage/horror frame (set).
    /// Assignable deals may stamp many legs (investigator + assets); singleton when
    /// single-target. **Not** [`Self::Target`] (deal addressed party — often the inv).
    /// Recipients only — **not** assigned amounts. Point PI uses [`Self::Legs`].
    Subjects,
    /// AmountPlan **assigned legs** on the current affliction frame: each leg is
    /// `(subject, affliction kind, amount)` after Assign (or DETERMINED ≡ assigned).
    /// Cancel / reduce ≤N **points** reads this scene — **not** [`Self::Subjects`].
    Legs,
    /// Acting investigator of the hooked effect/draw/evade frame (e.g. evader / drawer).
    Actor,
    /// Projected modified skill value after revealing a chaos token (ST.3).
    ModifiedSkillValue,
    /// Revealed chaos token kind on the ST.3 frame (e.g. `"auto_fail"`).
    TokenKind,
    /// Enemy attack damage amount on the hooked `seq.enemy.attack` frame.
    AttackDamage,
    /// Revealed chaos token symbol set during the current skill test.
    RevealedSymbols,
    /// `seq.framework.phase_boundary` params: `mythos` / `investigation` / `enemy` / `upkeep`.
    Phase,
    /// `seq.framework.phase_boundary` / `seq.framework.round_boundary` params: `begins` / `ends`.
    Boundary,
    /// Numeric modifier of the revealed chaos token on ST.3 (e.g. `< 0` for Sure Gamble 01556).
    TokenModifier,
    /// Damage points on the current `seq.effect.deal` frame (payload `damage`).
    /// **Not** investigator damage taken (`Char` has no damage name).
    Damage,
    /// Horror points on the current `seq.effect.deal` frame (payload `horror`).
    /// **Not** [`CharName::Horror`] (investigator horror taken).
    Horror,
}

/// Structural / token projections off a [`Val`] (world `CardType`, etc.).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjField {
    /// Printed [`crate::world::CardType`] on a **card** entity
    /// (asset/event/skill/treachery/enemy/location/investigator/…).
    /// **Not** MoveFlow subject class — use [`StepField::SubjectKind`] on `seq.effect.move`.
    CardType,
    /// Weakness subtype / flag on a card entity (`true` / `false` lit).
    IsWeakness,
    /// Trait set on a card entity (checked via `CondTagged::Includes`).
    Traits,
}

/// Quantity / characteristic names read from the world (not phrase Cond atoms).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CharName {
    Clues,
    RemainingSanity,
    Resources,
    Horror,
}

/// Closed set language for [`Val::Count`] / [`Val::EachIn`].
///
/// When the outer key already names `enemy` / `investigator`, hang location
/// (and other feature filters) on the set: `{ "at": location_of(...) }`.
/// Do **not** repeat `"entity"` there. Other seats (`target`, `bearer`, `card`,
/// `controlled_by`, `count.set`, Ask `filter`) still write `matching.entity`.
/// Do **not** bake type+location into set names (`enemies_at` / `investigators_at`).
/// Hand seats stay composable [`Val`]s — do **not** bake `*_controller_location`
/// into the set name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SetSpec {
    InvestigatorsInGame,
    /// Cards in an investigator's hand (`ref` controller / …).
    CardsInHandOf(Box<Val>),
    /// Entities matching a structured [`CandidateFilter`] (composable set; no phrase sugar).
    Matching(Box<CandidateFilter>),
    /// Filter hung on the set. Entity comes from the outer key (`enemy` / `investigator`).
    KeyedFilter(Box<KeyedSetFilter>),
}

impl SetSpec {
    /// `matching` entity set, optionally filtered by location Val.
    pub fn matching_at(entity: FilterEntity, at: Option<Val>) -> Self {
        Self::Matching(Box::new(CandidateFilter {
            entity,
            zones: Vec::new(),
            at,
            exhausted: None,
            owned_by: None,
            controlled_by: None,
            card_types: Vec::new(),
            traits: None,
            keywords: Vec::new(),
            keyword_exclude: Vec::new(),
            revealed: None,
            other_than: None,
            max_level: None,
            story: None,
            engaged_with: None,
            card_code: None,
            no_enemies: None,
            max_remaining_sanity: None,
            r#in: None,
        }))
    }

    /// Set whose entity is supplied by outer key `enemy` / `investigator`.
    pub fn keyed_at(at: Val) -> Self {
        Self::KeyedFilter(Box::new(KeyedSetFilter {
            at: Some(at),
            ..KeyedSetFilter::default()
        }))
    }
}

impl Serialize for SetSpec {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::InvestigatorsInGame => serializer.serialize_str("investigators_in_game"),
            Self::CardsInHandOf(who) => {
                use serde::ser::SerializeMap;
                let mut map = serializer.serialize_map(Some(1))?;
                map.serialize_entry("cards_in_hand_of", who)?;
                map.end()
            }
            Self::Matching(filter) => {
                use serde::ser::SerializeMap;
                let mut map = serializer.serialize_map(Some(1))?;
                map.serialize_entry("matching", filter)?;
                map.end()
            }
            Self::KeyedFilter(filter) => filter.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for SetSpec {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        match value {
            serde_json::Value::String(s) if s == "investigators_in_game" => {
                Ok(Self::InvestigatorsInGame)
            }
            serde_json::Value::Object(map) => {
                if map.contains_key("cards_in_hand_of") {
                    if map.len() != 1 {
                        return Err(serde::de::Error::custom(
                            "cards_in_hand_of set must not carry extra fields",
                        ));
                    }
                    let who: Val = serde_json::from_value(
                        map.get("cards_in_hand_of")
                            .cloned()
                            .unwrap_or(serde_json::Value::Null),
                    )
                    .map_err(serde::de::Error::custom)?;
                    return Ok(Self::CardsInHandOf(Box::new(who)));
                }
                if map.contains_key("matching") {
                    if map.len() != 1 {
                        return Err(serde::de::Error::custom(
                            "matching set must not carry extra fields",
                        ));
                    }
                    let filter: CandidateFilter = serde_json::from_value(
                        map.get("matching")
                            .cloned()
                            .unwrap_or(serde_json::Value::Null),
                    )
                    .map_err(serde::de::Error::custom)?;
                    return Ok(Self::Matching(Box::new(filter)));
                }
                if map.contains_key("entity") {
                    return Err(serde::de::Error::custom(
                        "set entity belongs on matching; outer key enemy/investigator hangs filters on the set",
                    ));
                }
                let filter: KeyedSetFilter =
                    serde_json::from_value(serde_json::Value::Object(map))
                        .map_err(serde::de::Error::custom)?;
                Ok(Self::KeyedFilter(Box::new(filter)))
            }
            other => Err(serde::de::Error::custom(format!(
                "unsupported set spec: {other}"
            ))),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CmpOp {
    Eq,
    Le,
    Ge,
    Lt,
    Gt,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CreatedStep {
    Prev,
    SelfStep,
}

/// Land target for [`Val::Causing`]: nearest ancestor occasion envelope by `flow_id`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CausingLand {
    pub flow_id: FlowId,
}

/// Closed value / read-head language for [`CondTagged::Eq`] / [`CondTagged::Cmp`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Val {
    #[serde(rename = "lit")]
    Lit(ValLit),
    #[serde(rename = "ref")]
    Ref(EntityRef),
    #[serde(rename = "step")]
    Step(StepField),
    /// Reverse nest / provenance walk from the current leaf to a named-flow envelope,
    /// then read a [`StepField`] on that frame. Orthogonal to [`StepField::CauseSource`]
    /// (entity terminal). **Not** “whatever is on the current hooked leaf”.
    ///
    /// Default land = **nearest ancestor** whose `flow_id` matches [`CausingLand::flow_id`]
    /// (skip pure effect / assign leaves). Extra filters only when ambiguous (later).
    ///
    /// Guard Dog: `{ "causing": { "land": { "flow_id": "seq.enemy.attack" }, "step": "subject" } }`.
    #[serde(rename = "causing")]
    Causing {
        land: CausingLand,
        step: StepField,
    },
    #[serde(rename = "proj")]
    Proj {
        of: Box<Val>,
        field: ProjField,
    },
    #[serde(rename = "location_of")]
    LocationOf(Box<Val>),
    /// Controller of a card **or** investigator Val.
    /// Card → that card's controller; investigator id → **self** (basic-action ownership;
    /// no virtual default card). Used by "you defeat": `controller_of(cause_source)`.
    #[serde(rename = "controller_of")]
    ControllerOf(Box<Val>),
    /// Locations connected to a hub (entity → its location, or a location Val).
    #[serde(rename = "connecting_to")]
    ConnectingTo(Box<Val>),
    /// Coarse play class via [`crate::zone::place_is_in_play`] — lit `in_play` / `out_of_play`.
    #[serde(rename = "zone_of")]
    ZoneOf(Box<Val>),
    #[serde(rename = "char")]
    Char { of: Box<Val>, name: CharName },
    #[serde(rename = "count")]
    Count { set: SetSpec },
    /// Integer product of two numeric Vals (e.g. `2 × investigators_in_game`).
    #[serde(rename = "mul")]
    Mul(Box<Val>, Box<Val>),
    /// Every entity in a [`SetSpec`] (Flow env “each …” targets).
    #[serde(rename = "each_in")]
    EachIn(Box<SetSpec>),
    /// Threat area of an investigator / card bearer.
    #[serde(rename = "threat_area_of")]
    ThreatAreaOf(Box<Val>),
    #[serde(rename = "memory")]
    Memory { key: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ValLit {
    Bool(bool),
    Int(i32),
    Str(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum CondTagged {
    #[serde(rename = "always")]
    Always,
    #[serde(rename = "all")]
    All(Vec<Cond>),
    #[serde(rename = "any")]
    Any(Vec<Cond>),
    #[serde(rename = "not")]
    Not(Box<Cond>),
    /// Relation: `{"eq": [left, right]}`.
    #[serde(rename = "eq")]
    Eq(Val, Val),
    /// Membership: `{"includes": [set, elem]}` — elem ∈ set (e.g. source ∈ step.subjects).
    #[serde(rename = "includes")]
    Includes(Val, Val),
    #[serde(rename = "cmp")]
    Cmp { left: Val, op: CmpOp, right: Val },
    /// Prior / current settle CREATED count (effect-frame fact).
    #[serde(rename = "created_eq")]
    CreatedEq { step: CreatedStep, n: u32 },
    // Skill-test tags (also available via CondFlat sugar).
    #[serde(rename = "success")]
    Success(bool),
    #[serde(rename = "test_kind")]
    TestKind(TestKind),
    #[serde(rename = "fail_by_at_least")]
    FailByAtLeast(i32),
    #[serde(rename = "succeed_by_at_least")]
    SucceedByAtLeast(i32),
    #[serde(rename = "performing_is")]
    PerformingIs(EntityRef),
    /// Card controlled by a player investigator (≠ adventure/scenario sentinel).
    /// Arg = card Val (`ref:source` / lit / …). Own≠control.
    #[serde(rename = "controlled_by_player")]
    ControlledByPlayer(Val),
}

impl Cond {
    pub fn always() -> Self {
        Self::Tagged(CondTagged::Always)
    }

    pub fn eq(left: Val, right: Val) -> Self {
        Self::Tagged(CondTagged::Eq(left, right))
    }

    pub fn includes(set: Val, elem: Val) -> Self {
        Self::Tagged(CondTagged::Includes(set, elem))
    }

    pub fn all(xs: Vec<Cond>) -> Self {
        Self::Tagged(CondTagged::All(xs))
    }

    /// Normalize flat skill-test sugar into an explicit tree.
    pub fn normalize(&self) -> Cond {
        match self {
            Self::Flat(flat) => {
                let mut atoms = Vec::new();
                if let Some(s) = flat.success {
                    atoms.push(Cond::Tagged(CondTagged::Success(s)));
                }
                if let Some(k) = flat.test_kind {
                    atoms.push(Cond::Tagged(CondTagged::TestKind(k)));
                }
                if let Some(n) = flat.fail_by_at_least {
                    atoms.push(Cond::Tagged(CondTagged::FailByAtLeast(n)));
                }
                if let Some(n) = flat.succeed_by_at_least {
                    atoms.push(Cond::Tagged(CondTagged::SucceedByAtLeast(n)));
                }
                if let Some(p) = flat.performing_is {
                    atoms.push(Cond::Tagged(CondTagged::PerformingIs(p)));
                }
                match atoms.len() {
                    0 => Cond::always(),
                    1 => atoms.pop().unwrap(),
                    _ => Cond::Tagged(CondTagged::All(atoms)),
                }
            }
            Self::Tagged(CondTagged::All(xs)) => {
                Cond::Tagged(CondTagged::All(xs.iter().map(|c| c.normalize()).collect()))
            }
            Self::Tagged(CondTagged::Any(xs)) => {
                Cond::Tagged(CondTagged::Any(xs.iter().map(|c| c.normalize()).collect()))
            }
            Self::Tagged(CondTagged::Not(c)) => {
                Cond::Tagged(CondTagged::Not(Box::new(c.normalize())))
            }
            other => other.clone(),
        }
    }

    pub fn is_structurally_empty_flat(&self) -> bool {
        matches!(
            self,
            Self::Flat(CondFlat {
                success: None,
                test_kind: None,
                fail_by_at_least: None,
                succeed_by_at_least: None,
                performing_is: None,
            })
        )
    }
}

impl Val {
    pub fn lit_str(s: impl Into<String>) -> Self {
        Self::Lit(ValLit::Str(s.into()))
    }

    pub fn lit_int(n: i32) -> Self {
        Self::Lit(ValLit::Int(n))
    }

    pub fn lit_bool(b: bool) -> Self {
        Self::Lit(ValLit::Bool(b))
    }

    pub fn entity(r: EntityRef) -> Self {
        Self::Ref(r)
    }

    pub fn step(f: StepField) -> Self {
        Self::Step(f)
    }

    pub fn causing(land_flow_id: impl Into<FlowId>, step: StepField) -> Self {
        Self::Causing {
            land: CausingLand {
                flow_id: land_flow_id.into(),
            },
            step,
        }
    }

    pub fn proj(of: Val, field: ProjField) -> Self {
        Self::Proj {
            of: Box::new(of),
            field,
        }
    }

    pub fn location_of(of: Val) -> Self {
        Self::LocationOf(Box::new(of))
    }

    pub fn controller_of(of: Val) -> Self {
        Self::ControllerOf(Box::new(of))
    }

    pub fn connecting_to(of: Val) -> Self {
        Self::ConnectingTo(Box::new(of))
    }

    pub fn zone_of(of: Val) -> Self {
        Self::ZoneOf(Box::new(of))
    }

    pub fn memory(key: impl Into<String>) -> Self {
        Self::Memory { key: key.into() }
    }

    pub fn each_in(set: SetSpec) -> Self {
        Self::EachIn(Box::new(set))
    }

    pub fn threat_area_of(of: Val) -> Self {
        Self::ThreatAreaOf(Box::new(of))
    }
}

/// Nest env value: int, catalog string literal, or composable [`Val`].
///
/// **Banned sugar strings** (must be [`Val`] instead): `controller_location`,
/// `source_location`, `each_at_controller_location`, `*_threat_area`, …
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EnvValue {
    Int(i32),
    /// Composable read-head (`location_of` / `ref` / `each_in` / …).
    Val(Val),
    /// Catalog / mode / skill literals only — **not** location/each sugars.
    Str(String),
}

/// Env string literals that are phrase sugar and must be written as [`Val`].
pub const BANNED_ENV_SUGAR: &[&str] = &[
    "controller_location",
    "source_location",
    "performing_location",
    "each_at_controller_location",
    "each_at_source_location",
    "each_enemy_at_controller_location",
    "each_enemy_at_source_location",
    "enemies_at_controller_location",
    "enemies_at",
    "investigators_at",
    "attach_controller_location",
    "controller_threat_area",
    "source_threat_area",
    // Invented attack-frame / step / set seat sugars — use Val::Step / Val::Causing / Val::EachIn.
    "attack_subject",
    "mover",
    "step_subject",
    "all_enemies",
];

impl EnvValue {
    pub fn as_ref_name(&self) -> Option<&str> {
        match self {
            Self::Str(s) => Some(s.as_str()),
            Self::Val(Val::Ref(r)) => Some(match r {
                EntityRef::Controller => "controller",
                EntityRef::Source => "source",
                EntityRef::Performing => "performing",
                EntityRef::ActiveInvestigator => "active_investigator",
                EntityRef::Triggerer => "triggerer",
            }),
            Self::Val(Val::Memory { .. }) => None, // handled via validate_val
            Self::Int(_) | Self::Val(_) => None,
        }
    }

    pub fn is_allowed_ref(s: &str) -> bool {
        matches!(
            s,
            "controller"
                | "performing"
                | "source"
                | "active_investigator"
                | "triggerer"
        ) || s.starts_with("memory:")
    }

    pub fn is_banned_sugar(s: &str) -> bool {
        BANNED_ENV_SUGAR.contains(&s) || s.starts_with("count:")
    }
}

/// Sequence group（序列组）— And/Then **side** content.
///
/// Wire:
/// - **single step**: bare [`EffIr`] (usually one `flow`) — **not** `{ "group": [flow] }`
/// - **multi-step / explicit boundary**: `{ "group": [ <EffIr>, … ] }` (len ≥ 1)
///
/// Use the `{ "group": [...] }` shell **only when the connector side needs a group
/// boundary** (multiple steps). Do **not** wrap every lone flow in `{group}`.
///
/// **Not** [`AbilitySpecIr::effects`] — that is [`EffectBody`] (flows array).
/// **≠** [`EffIr::Seq`] (Seq is non-connector structural order elsewhere).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeqGroup {
    pub group: Vec<EffIr>,
}

impl SeqGroup {
    pub fn one(step: EffIr) -> Self {
        Self { group: vec![step] }
    }
}

impl Serialize for SeqGroup {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.group.as_slice() {
            // Single-flow / single-step side: write the Eff directly (no {group:[…]} shell).
            [only] => only.serialize(serializer),
            steps => {
                use serde::ser::SerializeMap;
                let mut map = serializer.serialize_map(Some(1))?;
                map.serialize_entry("group", &steps)?;
                map.end()
            }
        }
    }
}

impl<'de> Deserialize<'de> for SeqGroup {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        match value {
            serde_json::Value::Object(ref map)
                if map.len() == 1 && map.contains_key("group") =>
            {
                let items = map.get("group").and_then(|v| v.as_array()).ok_or_else(|| {
                    serde::de::Error::custom("SeqGroup.group must be a non-empty array")
                })?;
                if items.is_empty() {
                    return Err(serde::de::Error::custom("SeqGroup.group must be non-empty"));
                }
                // Degenerate `{ "group": [ one_flow ] }` is accepted on load but
                // round-trips back to the bare Eff (serialize collapses one-step).
                let mut group = Vec::with_capacity(items.len());
                for item in items {
                    group.push(
                        serde_json::from_value(item.clone())
                            .map_err(serde::de::Error::custom)?,
                    );
                }
                Ok(Self { group })
            }
            serde_json::Value::Array(_) => Err(serde::de::Error::custom(
                "And/Then side is not a bare steps array; use one Eff or {\"group\":[…]} when multi-step",
            )),
            other => {
                let step: EffIr =
                    serde_json::from_value(other).map_err(serde::de::Error::custom)?;
                Ok(Self::one(step))
            }
        }
    }
}

/// Ability `effects` / ST.7 body — a **composition of flows**, always a JSON **array**.
///
/// Wire: `[ <EffIr>, … ]` with length ≥ 1.
/// - multi-step: several `flow` (etc.) entries
/// - **single-flow: still a one-item list** — not a bare `{ "flow": … }` object
///
/// **Rejects** a bare Eff object and `{ "group": [...] }` at this root. The `{group}`
/// shell is only for And/Then **sides** that need an explicit multi-step boundary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EffectBody {
    pub steps: Vec<EffIr>,
}

impl EffectBody {
    pub fn one(step: EffIr) -> Self {
        Self { steps: vec![step] }
    }

    pub fn steps(&self) -> &[EffIr] {
        &self.steps
    }
}

impl Serialize for EffectBody {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.steps.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for EffectBody {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        match value {
            serde_json::Value::Array(items) => {
                if items.is_empty() {
                    return Err(serde::de::Error::custom(
                        "effects must be a non-empty array of flows",
                    ));
                }
                let mut steps = Vec::with_capacity(items.len());
                for item in items {
                    steps.push(
                        serde_json::from_value(item).map_err(serde::de::Error::custom)?,
                    );
                }
                Ok(Self { steps })
            }
            serde_json::Value::Object(ref map)
                if map.len() == 1 && map.contains_key("group") =>
            {
                Err(serde::de::Error::custom(
                    "ability effects must not use {\"group\":[...]} shell; write a flows array (group shell is only for And/Then sides)",
                ))
            }
            serde_json::Value::Object(_) => Err(serde::de::Error::custom(
                "ability effects must be a JSON array of flows (single-flow = [flow], not a bare flow object)",
            )),
            other => Err(serde::de::Error::custom(format!(
                "ability effects must be a non-empty JSON array of flows, got {other}"
            ))),
        }
    }
}

/// Where an initiator body is inserted on the skill-test schedule.
///
/// These are assembly points, not response-window hooks. Other abilities still
/// subscribe with `(flow_id, slot)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SkillTestInsertAt {
    /// ST.1 frame exists; before ST.2 commit. Folds that must be live for the whole test mount here.
    #[serde(rename = "after_st_1_frame")]
    AfterSt1Frame,
    /// ST.6 locked `success` / `succeed_by` / `fail_by`, and the ST.6 AFTER window has closed.
    #[serde(rename = "after_st_6_after_window")]
    AfterSt6AfterWindow,
    /// ST.7 apply batch. Success / fail are `if` conditions inside the body.
    #[serde(rename = "in_st_7_batch")]
    InSt7Batch,
    /// After ST.7 and retaliate / alert; before ST.8. Paper *after this test resolves*.
    #[serde(rename = "before_st_8")]
    BeforeSt8,
}

/// One initiator body inserted at a named schedule point.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkillTestInsert {
    pub at: SkillTestInsertAt,
    pub body: EffectBody,
}

pub fn skill_test_insert_body(
    inserts: &[SkillTestInsert],
    at: SkillTestInsertAt,
) -> Option<&EffectBody> {
    inserts.iter().find(|ins| ins.at == at).map(|ins| &ins.body)
}

fn is_skill_test_flow(eff: &EffIr) -> bool {
    matches!(eff, EffIr::Flow { flow_id, .. } if flow_id == "seq.skill_test")
}

/// Effect IR — closed M2 subset (no free `Do(Intent)`).
///
/// **Grimoire effect connectors** ([`Then`], [`And`]) are first-class — do **not**
/// substitute [`Seq`]. Card trees stamp **flow refs** only ([`Flow`]); whether a ref
/// **nests** vs runs in-frame is a **runtime relation to the parent frame** (§4.0.5),
/// decided at load/execute — **not** an AbilitySpec.effectss constructor.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum EffIr {
    #[serde(rename = "empty")]
    Empty,
    #[serde(rename = "pass")]
    Pass,
    /// Catalog / cast `seq.*` reference (`flow_id` + `env`).
    ///
    /// Wire: `{ "flow": { "flow_id", "env" } }`.
    /// **Does not** encode nest vs inline — that is judged vs the parent timing frame
    /// at load/execute ([15 §4.0.5](super)). A single ability body has no intrinsic nest.
    /// `flow_id: seq.skill_test` is this same leaf. Initiator bodies go in `inserts`,
    /// not in a separate `skill_test` constructor.
    #[serde(rename = "flow")]
    Flow {
        flow_id: FlowId,
        #[serde(default)]
        env: BTreeMap<String, EnvValue>,
        /// Initiator bodies at skill-test schedule points. Empty on every other flow.
        ///
        /// Wire, only when `flow_id` is `seq.skill_test`:
        /// `{ "flow": { "flow_id": "seq.skill_test", "env", "inserts"?: [ { "at", "body" } ] } }`.
        /// Framework bricks (ST.2–ST.5, ST.6 lock/window, ST.8) stay on `seq.skill_test`.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        inserts: Vec<SkillTestInsert>,
    },
    /// Structural ordered steps **without** Grimoire connector force.
    ///
    /// **Not** paper **And** / **Then** — those are [`And`] / [`Then`] with [`SeqGroup`] sides.
    /// Reserved for compile expansions / non-connector sequencing.
    #[serde(rename = "seq")]
    Seq(Vec<EffIr>),
    /// Grimoire **Then** — joins two **sequence groups** (前后序列组), not two leaves.
    ///
    /// - `before` / `then`: [`SeqGroup`] sides (single step = bare Eff; multi-step =
    ///   `{ "group": [...] }` only when a group boundary is needed).
    /// - Post side runs **only if** the front side successfully resolved (CREATED ≥ 1).
    /// - **After rule**: Afters from `before` must **not** nest into / interrupt `before`;
    ///   the `then` side has timing priority over those Afters.
    ///
    /// Wire example (single-flow sides):  
    /// `{ "then": { "before": { "flow": … }, "then": { "flow": … } } }`.  
    /// Not a timing slot; ≠ [`If`]'s `then` branch (under `"if"`).
    /// Multi-step paper Then chains right-assoc nest this form.
    #[serde(rename = "then")]
    Then {
        before: SeqGroup,
        #[serde(rename = "then")]
        then: SeqGroup,
    },
    /// Grimoire **And** — joins two **sequence groups** / effect aspects (Effects entry).
    ///
    /// Example paper: "Gain 3 resources and draw 1 card."
    /// - Each side is a [`SeqGroup`] (not a bare leaf type).
    /// - Resolve **each** group as much as able (no CREATED gate between sides — ≠ [`Then`]).
    /// - **All** sides have timing priority over Afters from **any** side.
    ///
    /// Wire example (single-flow sides):  
    /// `{ "and": { "left": { "flow": … }, "right": { "flow": … } } }`.  
    /// Multi-step side uses `{ "group": […] }` only when that side needs a boundary.
    /// **Not** [`Seq`].
    #[serde(rename = "and")]
    And {
        left: SeqGroup,
        right: SeqGroup,
    },
    #[serde(rename = "if")]
    If {
        pred: Cond,
        then: Box<EffIr>,
        #[serde(rename = "else")]
        else_branch: Box<EffIr>,
    },
    /// Player Interaction ask — translation stamps **what** to choose, not **how**.
    ///
    /// - [`CandidatesIr`]: structured filter / options — **no** phrase `candidates_spec` DSL
    /// - Gate owns overdue defaults (`first_viable`, …) — **no** `default_spec` here
    #[serde(rename = "ask")]
    Ask {
        ask_id: String,
        kind: String,
        candidates: CandidatesIr,
        bind_key: String,
        /// `assign_amount` 点数上限（纸面 *up to N*）。Ask 约束份额；**不是** flow env。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_total: Option<i32>,
        cont: Box<EffIr>,
    },
    /// Repeat `body` `times` times. Used for *for each point you fail by* inside `in_st_7_batch`.
    ///
    /// Wire: `{ "repeat": { "times": { "step": "fail_by" }, "body": [ Eff, … ] } }`.
    #[serde(rename = "repeat")]
    Repeat {
        times: Val,
        body: EffectBody,
    },
}

/// Ask candidate universe — structured [`CandidateFilter`] or option ids.
///
/// **Rejects** phrase DSL strings (`exhausted_enemy_at:controller_location`, …).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum CandidatesIr {
    #[serde(rename = "filter")]
    Filter(CandidateFilter),
    /// Union of multiple structured [`CandidateFilter`]s (replaces compound entity/pool sugars).
    #[serde(rename = "any_of")]
    AnyOf(Vec<CandidateFilter>),
    #[serde(rename = "options")]
    Options(Vec<String>),
}

/// Entity class for [`CandidateFilter`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilterEntity {
    Enemy,
    Investigator,
    Location,
    Card,
    /// AmountPlan assigned leg: `(subject, damage|horror, amount)` — a **point
    /// bucket**, not a world entity. Universe is typically `{ "step": "legs" }`.
    AmountLeg,
}

/// Trait polarity on [`CandidateFilter`] — one field, not twin include/exclude sugars.
///
/// | JSON | Meaning |
/// |---|---|
/// | `["Arkham"]` | must have **all** (shorthand) |
/// | `{ "all": […] }` | must have all |
/// | `{ "any": […] }` | must have any (OR) |
/// | `{ "none": ["Elite"] }` | must have **none** (*non-[[Elite]]*) |
///
/// **Ban** top-level `trait_exclude` / `traits_any` / bool `elite`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TraitsConstraint {
    AllList(Vec<String>),
    Polar {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        all: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        any: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        none: Vec<String>,
    },
}

impl TraitsConstraint {
    pub fn none_of(traits: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self::Polar {
            all: Vec::new(),
            any: Vec::new(),
            none: traits.into_iter().map(Into::into).collect(),
        }
    }

    pub fn none_list(&self) -> &[String] {
        match self {
            Self::AllList(_) => &[],
            Self::Polar { none, .. } => none.as_slice(),
        }
    }

    pub fn any_list(&self) -> &[String] {
        match self {
            Self::AllList(_) => &[],
            Self::Polar { any, .. } => any.as_slice(),
        }
    }

    pub fn all_list(&self) -> &[String] {
        match self {
            Self::AllList(xs) => xs.as_slice(),
            Self::Polar { all, .. } => all.as_slice(),
        }
    }
}

/// Structural candidate filter (design/21) — composable fields + [`Val`] seats.
///
/// First-pass translation writes these fields explicitly; **no** preset phrase sugars.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CandidateFilter {
    pub entity: FilterEntity,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub zones: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<Val>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exhausted: Option<bool>,
    /// Deckbuilding / permanent **owner** (who owns the card in their deck / as bearer
    /// of a weakness). **Not** dynamic in-play control — use [`Self::controlled_by`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owned_by: Option<Val>,
    /// Dynamic in-play **controller** (`controller_id`). Scalar Val = exact controller;
    /// set Val (`each_in` / …) = controller ∈ set. 01526: investigators at your location.
    /// **Not** [`Self::owned_by`] (ownership ≠ control).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub controlled_by: Option<Val>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub card_types: Vec<String>,
    /// Trait polarity (`all` / `any` / `none`); array shorthand = all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub traits: Option<TraitsConstraint>,
    /// Printed or gained keywords the candidate must have.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keywords: Vec<String>,
    /// Keywords the candidate must not have. Massive exclusion uses
    /// `keyword_exclude: ["massive"]` — there is no `exclude_massive` switch.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keyword_exclude: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revealed: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other_than: Option<Val>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_level: Option<u32>,
    /// `Some(false)` = exclude story assets.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story: Option<bool>,
    /// Evade universe: engaged with this seat (usually controller).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engaged_with: Option<Val>,
    /// Match a specific card code (e.g. `"01117"` Lita Chantler, `"01514"` Wendy's Amulet).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_code: Option<String>,
    /// Location constraint: location currently has no enemies (`01550` Elusive).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no_enemies: Option<bool>,
    /// Investigator constraint: remaining sanity ≤ N (`01175` Screeching Byakhee).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_remaining_sanity: Option<i32>,
    /// Membership: candidate id ∈ evaluated set Val (`step.subjects`, `step.legs`,
    /// `each_in`, …). Multi-target Ask / `assign_amount` reuse this; **not** a
    /// card-specific candidates kind. For [`FilterEntity::AmountLeg`], `in` is the
    /// assigned-amount universe (must not be `step.subjects` — recipients ≠ points).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#in: Option<Val>,
}

/// Filter hung on a set whose outer key already names `enemy` or `investigator`.
/// Same feature fields as [`CandidateFilter`], without `entity`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyedSetFilter {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub zones: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<Val>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exhausted: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owned_by: Option<Val>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub controlled_by: Option<Val>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub card_types: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub traits: Option<TraitsConstraint>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keywords: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keyword_exclude: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revealed: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other_than: Option<Val>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_level: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engaged_with: Option<Val>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no_enemies: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_remaining_sanity: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#in: Option<Val>,
}

/// Limit rule — closed. Runtime remaining count is not stored here.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, untagged)]
pub enum LimitIr {
    OncePer {
        once_per: LimitPeriod,
    },
    GroupOncePer {
        group_once_per: LimitPeriod,
    },
    NPer {
        per: LimitPeriod,
        n: u32,
    },
    Unlimited {
        unlimited: bool,
    },
    /// Bare `"unlimited"` string.
    UnlimitedStr(UnlimitedToken),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LimitPeriod {
    Round,
    Phase,
    Game,
    /// Investigator turn (12104 "first time … each turn").
    Turn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnlimitedToken {
    Unlimited,
}

/// Re-export initiation [`PlayForm`](crate::initiation::PlayForm) for AbilitySpec IR.
///
/// Fast is **not** a kind, **not** a Cond, **not** an invented action in `costs`.
/// JSON: `play_action` (default) | `fast_window` | `fast_timing`.
pub use crate::initiation::PlayForm;

/// Pay-segment settle tree — **same `EffIr` composition as [`EffectBody`]**.
///
/// `costs` = **perform** Pay mount only (colon additional fees → Pay → AOO → Resolve).
/// **Not** Play printed resource / Activate `[action]` channel fees (those FoldCost
/// outside AbilitySpec). No second cost AST. Leaves: exhaust / discard / spend_token /
/// perform spend_resources / FAQ additional spend_action / …
///
/// Wire: JSON array of [`EffIr`] (may be **empty**). Same shape as `effects`, except
/// empty is allowed (no Pay leaves).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PayBody {
    pub steps: Vec<EffIr>,
}

impl PayBody {
    pub fn empty() -> Self {
        Self { steps: Vec::new() }
    }

    pub fn one(step: EffIr) -> Self {
        Self { steps: vec![step] }
    }

    pub fn steps(&self) -> &[EffIr] {
        &self.steps
    }
}

impl Serialize for PayBody {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.steps.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for PayBody {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        match value {
            serde_json::Value::Array(items) => {
                let mut steps = Vec::with_capacity(items.len());
                for item in items {
                    steps.push(
                        serde_json::from_value(item).map_err(serde::de::Error::custom)?,
                    );
                }
                Ok(Self { steps })
            }
            serde_json::Value::Object(ref map)
                if map.len() == 1 && map.contains_key("group") =>
            {
                Err(serde::de::Error::custom(
                    "ability costs must not use {\"group\":[...]} shell; write a flows array (same as effects)",
                ))
            }
            serde_json::Value::Object(_) => Err(serde::de::Error::custom(
                "ability costs must be a JSON array of flows (Pay settle tree; isomorphic with effects)",
            )),
            other => Err(serde::de::Error::custom(format!(
                "ability costs must be a JSON array of flows (may be empty), got {other}"
            ))),
        }
    }
}

/// Explicit active zone when an ability is mounted outside play (06 §3.2.6 / schema §2.2).
///
/// Default when omitted = `in_play` (or `play`/`revelation` channel default).
/// Only set explicitly when card text specifies an out-of-play active zone (e.g. `01513` Dark Memory in `hand`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActiveZoneIr {
    InPlay,
    Hand,
    Committed,
    Discard,
    OutOfPlay,
}

/// Full loadable ability spec.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AbilitySpecIr {
    pub ability_id: AbilityId,
    pub ability_kind: AbilityKind,
    /// Explicit active zone when mounted outside play (omit = default `in_play`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_zone: Option<ActiveZoneIr>,
    /// Bold designator (`Fight.` / `Evade.` / …). Attribute only — not a default flow.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action_type: Option<ActionTypeIr>,
    /// PlayForm. Default `play_action`; omit on non-play. Printed Fast **must** set
    /// `fast_window` (untimed) or `fast_timing` (hook WHEN/AFTER/WOULD).
    #[serde(default, skip_serializing_if = "PlayForm::skip_if_play_action")]
    pub play_form: PlayForm,
    pub hook: AbilityHookIr,
    pub condition: Cond,
    pub limit: LimitIr,
    /// Pay mount only (initiation Pay → AOO → Resolve). Settle tree **isomorphic**
    /// with [`effects`](Self::effects) — ordinary [`EffIr`] flows, not a second AST.
    #[serde(default)]
    pub costs: PayBody,
    /// Ability body — always a flows **array** ([`EffectBody`]); single-flow = length 1.
    /// **No** bare flow object; **no** `{ "group": [...] }` shell (And/Then sides only).
    pub effects: EffectBody,
}

/// Catalog / cast `flow_id`s accepted on [`EffIr::Flow`].
///
/// Whitelist membership ≠ runtime nest — nest vs in-frame is judged vs parent (§4.0.5).
pub const NEST_FLOW_WHITELIST: &[&str] = &[
    "seq.draw.investigator",
    "seq.draw.investigator.d1_collect",
    "seq.draw.investigator.d2_reveal",
    "seq.draw.investigator.d3_enter_hand",
    "seq.draw.encounter",
    "seq.draw.encounter.g1_draw",
    "seq.draw.encounter.g2_peril",
    "seq.draw.encounter.g4_resolve",
    "seq.effect.gain_resource",
    "seq.ability.resolve",
    // 12126 Forbidden Secrets (complex sample)
    "seq.effect.register",
    "seq.skill_test",
    // Detachable ST.1–ST.8 envelopes (skill_test::SKILL_TEST_STEP_FLOWS)
    "seq.skill_test.st_1_begin",
    "seq.skill_test.st_2_commit",
    "seq.skill_test.st_3_reveal",
    "seq.skill_test.st_4_symbol",
    "seq.skill_test.st_5_calculate",
    "seq.skill_test.st_6_determine",
    "seq.skill_test.st_7_apply",
    "seq.skill_test.st_8_end",
    "seq.effect.place_clue",
    // NotZ B2/B3 — weakness + timed play leaves
    "seq.zone.move",
    "seq.effect.discard_card",
    // NotZ B4 — revelation choice / fail-by
    "seq.effect.place_doom",
    "seq.effect.lose_resources",
    // Spend envelopes (Pay / "spend" paper) — kernel still lose_* (§4.0.5 nest/inline).
    "seq.effect.spend_resources",
    "seq.effect.spend_action",
    // NotZ B5 — Downpour / Crossfire / M1911
    "seq.effect.lose_action",
    "seq.action.fight",
    // NotZ B6 — Raising Suspicions / location abilities
    "seq.effect.heal",
    "seq.effect.move",
    "seq.engage",
    // NotZ B7 — easy player/encounter leaves
    "seq.effect.discover_clue",
    "seq.enemy.attack",
    // NotZ B9 — Black Chamber ready after failed place-clue
    "seq.effect.ready",
    // NotZ B11 — Shove off / Hand-Crank
    "seq.action.evade",
    "seq.action.investigate",
    // NotZ B12 — Counterattack / French Hill / Culvert / Aerial
    "seq.interrupt.cancel",
    "seq.effect.place_token",
    // Spend Uses / ammo / charge / secret / supply (Pay or effect leaf).
    "seq.effect.spend_token",
    "seq.effect.resign",
    "seq.effect.exhaust",
    // Revised Core R3 — Cunning Distraction automatic evade
    "seq.effect.evade",
    // Dealing Damage/Horror (Grimoire). Always Assign then Apply.
    // Single-target cases (attack to one enemy, direct) still Assign: one legal recipient.
    "seq.effect.deal",
    // Cancel assigned damage/horror (01684 paper "Cancel ≤N"). Handler unwraps to
    // internal point reduction; translation writes this named flow only. ≠ interrupt.cancel.
    "seq.effect.cancel_damage_horror",
    // Place doom then threshold advance (01166 / 01513 / 12124) —
    // place_doom does **not** default-advance; nest real FP `seq.agenda.advance`.
    "seq.agenda.advance",
    // Audited R1–R6 leaves: spend clue (to pool), gain clue (≠ discover),
    // remove token (physical kernel ≠ spend), gain additional action, replace instead.
    "seq.effect.spend_clue",
    "seq.effect.gain_clue",
    "seq.effect.remove_token",
    "seq.effect.gain_action",
    "seq.replace.instead",
    // R10+ leaves: search / look_at / disengage / chaos token / play_card / attach / move_token / trauma / xp / scenario
    "seq.effect.search",
    "seq.effect.look_at",
    "seq.effect.disengage",
    "seq.effect.play_card",
    "seq.effect.reveal_chaos_token",
    "seq.effect.return_chaos_token",
    "seq.effect.modify_chaos_token",
    "seq.effect.attach",
    "seq.effect.move_token",
    "seq.effect.remove_from_game",
    "seq.effect.suffer_trauma",
    "seq.effect.modify_xp",
    "seq.effect.take_control",
    // Return control to adventure sentinel (scenario / encounter).
    "seq.effect.release_control",
    "seq.play_card",
    "seq.scenario.resolution",
    "seq.act.advance",
    "seq.effect.reveal",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AbilityIrError {
    Serde(String),
    EmptyAbilityId,
    EmptyFlowId,
    EmptyFlatCondition,
    NestFlowNotWhitelisted(String),
    NestEnvBadRef(String),
    NestEnvEmptyMemoryKey,
    SeqTooShort,
    /// Then/And side [`SeqGroup`] must contain ≥ 1 step.
    SeqGroupEmpty,
    AskEmptyBind,
    LimitNZero,
    LimitUnlimitedFalse,
    LegacySt6ResolveName,
    MemoryEqEmptyKey,
    /// `play_form: fast_window|fast_timing` is only legal on `ability_kind: play`.
    PlayFormOnNonPlay,
}

impl std::fmt::Display for AbilityIrError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Serde(e) => write!(f, "serde: {e}"),
            Self::EmptyAbilityId => write!(f, "ability_id empty"),
            Self::EmptyFlowId => write!(f, "hook.flow_id empty"),
            Self::EmptyFlatCondition => {
                write!(f, "condition flat object has no atoms")
            }
            Self::NestFlowNotWhitelisted(id) => {
                write!(f, "flow flow_id not whitelisted: {id}")
            }
            Self::NestEnvBadRef(s) => write!(f, "flow env ref not closed: {s}"),
            Self::NestEnvEmptyMemoryKey => write!(f, "memory: ref missing key"),
            Self::SeqTooShort => write!(f, "seq needs at least 2 children"),
            Self::SeqGroupEmpty => write!(f, "sequence group needs at least 1 step"),
            Self::AskEmptyBind => write!(f, "ask.bind_key empty"),
            Self::LimitNZero => write!(f, "limit n must be >= 1"),
            Self::LimitUnlimitedFalse => write!(f, "unlimited: false is invalid"),
            Self::LegacySt6ResolveName => {
                write!(f, "use ST_6_DETERMINE; ST_6_RESOLVE_RESULT rejected")
            }
            Self::MemoryEqEmptyKey => write!(f, "memory_eq.key empty"),
            Self::PlayFormOnNonPlay => {
                write!(
                    f,
                    "play_form fast_window/fast_timing requires ability_kind play"
                )
            }
        }
    }
}

impl std::error::Error for AbilityIrError {}

/// Deserialize JSON into [`AbilitySpecIr`] then [`validate`].
pub fn load_ability_json(json: &str) -> Result<AbilitySpecIr, AbilityIrError> {
    // Hard-reject legacy wrong ST.6 wire name even before enum parse messages.
    if json.contains("ST_6_RESOLVE_RESULT") {
        return Err(AbilityIrError::LegacySt6ResolveName);
    }
    let spec: AbilitySpecIr =
        serde_json::from_str(json).map_err(|e| AbilityIrError::Serde(e.to_string()))?;
    validate(&spec)?;
    Ok(spec)
}

/// Deserialize a closed effect-body fragment (e.g. ST.7 plan body) then validate.
///
/// Accepts a bare [`EffIr`] tree or a non-empty steps array — **not** `{ "group": [...] }`.
pub fn load_eff_json(json: &str) -> Result<EffectBody, AbilityIrError> {
    let body: EffectBody =
        serde_json::from_str(json).map_err(|e| AbilityIrError::Serde(e.to_string()))?;
    validate_effect_body(&body)?;
    Ok(body)
}

pub fn validate(spec: &AbilitySpecIr) -> Result<(), AbilityIrError> {
    if spec.ability_id.is_empty() {
        return Err(AbilityIrError::EmptyAbilityId);
    }
    if spec.hook.flow_id.is_empty() {
        return Err(AbilityIrError::EmptyFlowId);
    }
    match spec.hook.slot {
        HookSlot::Simultaneous | HookSlot::After => {
            if spec.hook.timing_word.as_deref().unwrap_or("").is_empty() {
                return Err(AbilityIrError::Serde(
                    "hook.timing_word is required when slot is simultaneous or after".into(),
                ));
            }
        }
        HookSlot::Resolve => {
            if spec.hook.timing_word.is_some() {
                return Err(AbilityIrError::Serde(
                    "hook.timing_word is not used on resolve".into(),
                ));
            }
        }
        _ => {}
    }
    if is_retired_deal_flow(&spec.hook.flow_id) {
        return Err(AbilityIrError::Serde(format!(
            "hook.flow_id {} is retired; damage/horror hooks use seq.effect.deal",
            spec.hook.flow_id
        )));
    }
    if spec.hook.flow_id == "seq.encounter.revelation" {
        return Err(AbilityIrError::Serde(
            "hook.flow_id seq.encounter.revelation is retired; revelation uses seq.enter_hand".into(),
        ));
    }
    if spec.hook.flow_id == "seq.draw.encounter.g1_draw" {
        return Err(AbilityIrError::Serde(
            "hook.flow_id seq.draw.encounter.g1_draw is retired; 抽出时 uses seq.enter_hand simultaneous when".into(),
        ));
    }
    if spec.ability_kind == AbilityKind::Revelation && spec.hook.flow_id != "seq.enter_hand" {
        return Err(AbilityIrError::Serde(format!(
            "revelation hook.flow_id must be seq.enter_hand, got {}",
            spec.hook.flow_id
        )));
    }
    if spec.play_form.is_fast() && spec.ability_kind != AbilityKind::Play {
        return Err(AbilityIrError::PlayFormOnNonPlay);
    }
    validate_cond(&spec.condition)?;
    validate_limit(&spec.limit)?;
    validate_pay_body(&spec.costs)?;
    reject_channel_fees_in_costs(spec)?;
    validate_effect_body(&spec.effects)?;
    Ok(())
}

/// Printed Play resource / Activate `[action]` are **channel** FoldCost — not AbilitySpec.costs.
fn reject_channel_fees_in_costs(spec: &AbilitySpecIr) -> Result<(), AbilityIrError> {
    for step in spec.costs.steps() {
        if let EffIr::Flow { flow_id, .. } = step {
            if spec.ability_kind == AbilityKind::Play
                && flow_id == "seq.effect.spend_resources"
            {
                return Err(AbilityIrError::Serde(
                    "play printed resource cost is PLAY_CARD channel FoldCost — not AbilitySpec.costs (perform-colon fees only)".into(),
                ));
            }
            if spec.ability_kind == AbilityKind::Action
                && flow_id == "seq.effect.spend_action"
            {
                return Err(AbilityIrError::Serde(
                    "activate printed N-action cost ([action]/[action][action]/…) is Activate channel FoldCost — not AbilitySpec.costs (perform-colon fees only)".into(),
                ));
            }
        }
    }
    Ok(())
}

fn validate_pay_body(body: &PayBody) -> Result<(), AbilityIrError> {
    for step in &body.steps {
        validate_eff(step)?;
        reject_pay_lose_kernel(step)?;
    }
    Ok(())
}

/// Pay mount must use **spend** envelopes for resource/action — not bare `lose_*`.
///
/// `amount: 0` **may** appear in compiled IR (FoldCost can raise it). After fold, a
/// still-zero leaf is dropped at Pay expand — never settles as Spend(0). Validate
/// does **not** reject compile-time 0.
fn reject_pay_lose_kernel(eff: &EffIr) -> Result<(), AbilityIrError> {
    match eff {
        EffIr::Flow { flow_id, .. } => {
            if matches!(
                flow_id.as_str(),
                "seq.effect.lose_resources" | "seq.effect.lose_action"
            ) {
                return Err(AbilityIrError::Serde(format!(
                    "costs must not use {flow_id} directly; use seq.effect.spend_resources / spend_action envelope (kernel is still lose_*)"
                )));
            }
            Ok(())
        }
        EffIr::Seq(xs) => {
            for x in xs {
                reject_pay_lose_kernel(x)?;
            }
            Ok(())
        }
        EffIr::Then { before, then } => {
            for x in &before.group {
                reject_pay_lose_kernel(x)?;
            }
            for x in &then.group {
                reject_pay_lose_kernel(x)?;
            }
            Ok(())
        }
        EffIr::And { left, right } => {
            for x in &left.group {
                reject_pay_lose_kernel(x)?;
            }
            for x in &right.group {
                reject_pay_lose_kernel(x)?;
            }
            Ok(())
        }
        EffIr::If {
            then,
            else_branch,
            ..
        } => {
            reject_pay_lose_kernel(then)?;
            reject_pay_lose_kernel(else_branch)
        }
        EffIr::Ask { cont, .. } => reject_pay_lose_kernel(cont),
        EffIr::Repeat { body, .. } => {
            for x in &body.steps {
                reject_pay_lose_kernel(x)?;
            }
            Ok(())
        }
        EffIr::Empty | EffIr::Pass => Ok(()),
    }
}

fn validate_cond(c: &Cond) -> Result<(), AbilityIrError> {
    match c {
        Cond::Flat(_) if c.is_structurally_empty_flat() => {
            Err(AbilityIrError::EmptyFlatCondition)
        }
        Cond::Flat(flat) => {
            if let Some(n) = flat.fail_by_at_least {
                if n < 1 {
                    return Err(AbilityIrError::Serde(
                        "fail_by_at_least must be >= 1".into(),
                    ));
                }
            }
            if let Some(n) = flat.succeed_by_at_least {
                if n < 1 {
                    return Err(AbilityIrError::Serde(
                        "succeed_by_at_least must be >= 1".into(),
                    ));
                }
            }
            Ok(())
        }
        Cond::Tagged(CondTagged::All(xs)) | Cond::Tagged(CondTagged::Any(xs)) => {
            for x in xs {
                validate_cond(x)?;
            }
            Ok(())
        }
        Cond::Tagged(CondTagged::Not(inner)) => validate_cond(inner),
        Cond::Tagged(CondTagged::FailByAtLeast(n)) if *n < 1 => Err(AbilityIrError::Serde(
            "fail_by_at_least must be >= 1".into(),
        )),
        Cond::Tagged(CondTagged::SucceedByAtLeast(n)) if *n < 1 => Err(AbilityIrError::Serde(
            "succeed_by_at_least must be >= 1".into(),
        )),
        Cond::Tagged(CondTagged::Eq(l, r)) => {
            validate_val(l)?;
            validate_val(r)
        }
        Cond::Tagged(CondTagged::Includes(set, elem)) => {
            validate_val(set)?;
            validate_val(elem)
        }
        Cond::Tagged(CondTagged::Cmp { left, right, .. }) => {
            validate_val(left)?;
            validate_val(right)
        }
        Cond::Tagged(CondTagged::ControlledByPlayer(card)) => validate_val(card),
        Cond::Tagged(_) => Ok(()),
    }
}

fn implied_entity_for_env_key(key: &str) -> Option<FilterEntity> {
    match key {
        "enemy" => Some(FilterEntity::Enemy),
        "investigator" => Some(FilterEntity::Investigator),
        _ => None,
    }
}

fn validate_set_spec(set: &SetSpec, implied: Option<FilterEntity>) -> Result<(), AbilityIrError> {
    match set {
        SetSpec::InvestigatorsInGame => Ok(()),
        SetSpec::CardsInHandOf(who) => validate_val(who),
        SetSpec::Matching(f) => {
            if implied.is_some() {
                return Err(AbilityIrError::Serde(
                    "outer key enemy/investigator already names the set; hang filters on the set and do not write matching.entity"
                        .into(),
                ));
            }
            validate_filter(f)
        }
        SetSpec::KeyedFilter(f) => {
            if implied.is_none() {
                return Err(AbilityIrError::Serde(
                    "keyed set filter requires outer key enemy or investigator; other seats write matching.entity"
                        .into(),
                ));
            }
            validate_keyed_filter(f)
        }
    }
}

fn validate_val(v: &Val) -> Result<(), AbilityIrError> {
    validate_val_implied(v, None)
}

fn validate_val_implied(v: &Val, implied: Option<FilterEntity>) -> Result<(), AbilityIrError> {
    match v {
        Val::Memory { key } if key.is_empty() => Err(AbilityIrError::MemoryEqEmptyKey),
        Val::Causing { land, .. } if land.flow_id.is_empty() => Err(AbilityIrError::EmptyFlowId),
        Val::Proj { of, .. }
        | Val::LocationOf(of)
        | Val::ControllerOf(of)
        | Val::ConnectingTo(of)
        | Val::ZoneOf(of)
        | Val::Char { of, .. }
        | Val::ThreatAreaOf(of) => validate_val(of),
        Val::Count { set } => validate_set_spec(set, None),
        Val::Mul(a, b) => {
            validate_val(a)?;
            validate_val(b)
        }
        Val::EachIn(set) => validate_set_spec(set.as_ref(), implied),
        Val::Lit(_) | Val::Ref(_) | Val::Step(_) | Val::Causing { .. } | Val::Memory { .. } => {
            Ok(())
        }
    }
}

fn validate_limit(limit: &LimitIr) -> Result<(), AbilityIrError> {
    match limit {
        LimitIr::NPer { n, .. } if *n == 0 => Err(AbilityIrError::LimitNZero),
        LimitIr::Unlimited { unlimited: false } => Err(AbilityIrError::LimitUnlimitedFalse),
        _ => Ok(()),
    }
}

fn is_value_bind_query(id: &str) -> bool {
    matches!(
        id,
        "skill_willpower"
            | "skill_intellect"
            | "skill_combat"
            | "skill_agility"
            | "skill_any"
            | "horror"
            | "clues_on"
            | "resources"
            | "hand_count"
    )
}

fn is_retired_deal_flow(flow_id: &str) -> bool {
    matches!(
        flow_id,
        "seq.effect.take_damage" | "seq.effect.take_horror" | "seq.effect.deal.assignable"
    )
}

fn validate_cast_flow_env(
    flow_id: &FlowId,
    env: &BTreeMap<String, EnvValue>,
) -> Result<(), AbilityIrError> {
    if flow_id.is_empty() {
        return Err(AbilityIrError::EmptyFlowId);
    }
    if is_retired_deal_flow(flow_id) {
        return Err(AbilityIrError::Serde(format!(
            "{flow_id} is retired; write seq.effect.deal (Assign then Apply)"
        )));
    }
    if !NEST_FLOW_WHITELIST.contains(&flow_id.as_str()) {
        return Err(AbilityIrError::NestFlowNotWhitelisted(flow_id.clone()));
    }
            if env.contains_key("st7_plan") {
        // ST.7 slots live on EffIr::Flow — no string pointer / env shell.
        return Err(AbilityIrError::NestEnvBadRef("st7_plan".into()));
    }
    if env.contains_key("st7") {
        return Err(AbilityIrError::NestEnvBadRef("st7".into()));
    }
    // location −N shroud = expanded Register FoldStat @ on_begin;
    // ban env scalar sugar (same class as deal.damage_bonus).
    if env.contains_key("shroud_modifier") {
        return Err(AbilityIrError::NestEnvBadRef("shroud_modifier".into()));
    }
    // BuffType is Store payload discrimination (MODIFIER|RESTRICTION|LISTENER);
    // card IR expands FoldStat fields only — ban buff_type env sugar.
    if env.contains_key("buff_type") {
        return Err(AbilityIrError::NestEnvBadRef("buff_type".into()));
    }
    // seq.effect.evade kernel binds `enemy_id` — stamp `env.enemy` (Val / memory / each_in).
    // Ban generic `target` here (confuses place_doom-style targets; hides enemy set shape).
    if flow_id == "seq.effect.evade" {
        if env.contains_key("target") {
            return Err(AbilityIrError::NestEnvBadRef(
                "seq.effect.evade env.target (use env.enemy)".into(),
            ));
        }
        if !env.contains_key("enemy") {
            return Err(AbilityIrError::Serde(
                "seq.effect.evade must stamp env.enemy (EvadeSpec.enemy_id; each_in ok for multi)"
                    .into(),
            ));
        }
    }
    // seq.effect.deal: kind is damage|horror. Take-shaped env uses `target` only.
    // Fight-shaped env keeps `enemy` + `investigator` and does not stamp `target`.
    if flow_id == "seq.effect.deal" {
        match env.get("kind") {
            Some(EnvValue::Str(k)) if k == "damage" || k == "horror" => {}
            _ => {
                return Err(AbilityIrError::Serde(
                    "seq.effect.deal env.kind must be damage or horror".into(),
                ));
            }
        }
        if env.contains_key("target") {
            if env.contains_key("investigator") {
                return Err(AbilityIrError::NestEnvBadRef(
                    "seq.effect.deal env.investigator (use env.target)".into(),
                ));
            }
            if env.contains_key("enemy") {
                return Err(AbilityIrError::NestEnvBadRef(
                    "seq.effect.deal env.enemy (use env.target)".into(),
                ));
            }
        }
    }
    for (key, v) in env {
        match v {
            EnvValue::Int(_) => {}
            EnvValue::Val(val) => validate_val_implied(val, implied_entity_for_env_key(key))?,
            EnvValue::Str(s) => {
                if EnvValue::is_banned_sugar(s) {
                    return Err(AbilityIrError::NestEnvBadRef(s.clone()));
                }
                if let Some(name) = v.as_ref_name() {
                    if EnvValue::is_allowed_ref(name) {
                        if let Some(rest) = name.strip_prefix("memory:") {
                            if rest.is_empty() {
                                return Err(AbilityIrError::NestEnvEmptyMemoryKey);
                            }
                        }
                    } else if name.is_empty() {
                        return Err(AbilityIrError::NestEnvBadRef(name.into()));
                    }
                    // Non-ref strings are catalog literals (skill / mode / …).
                }
            }
        }
    }
    Ok(())
}

fn validate_skill_test_inserts(inserts: &[SkillTestInsert]) -> Result<(), AbilityIrError> {
    let mut seen = Vec::new();
    for ins in inserts {
        if seen.contains(&ins.at) {
            return Err(AbilityIrError::Serde(format!(
                "skill_test inserts duplicate at {:?}",
                ins.at
            )));
        }
        seen.push(ins.at);
        validate_effect_body(&ins.body)?;
    }
    Ok(())
}

fn is_this_skill_test_register(eff: &EffIr) -> bool {
    match eff {
        EffIr::Flow { flow_id, env, .. } if flow_id == "seq.effect.register" => {
            matches!(env.get("duration"), Some(EnvValue::Str(d)) if d == "this_skill_test")
        }
        _ => false,
    }
}

fn validate_effect_body(body: &EffectBody) -> Result<(), AbilityIrError> {
    if body.steps.is_empty() {
        return Err(AbilityIrError::SeqGroupEmpty);
    }
    for step in &body.steps {
        validate_eff(step)?;
    }
    Ok(())
}

fn validate_seq_group(g: &SeqGroup) -> Result<(), AbilityIrError> {
    if g.group.is_empty() {
        return Err(AbilityIrError::SeqGroupEmpty);
    }
    for step in &g.group {
        validate_eff(step)?;
    }
    Ok(())
}

fn validate_eff(eff: &EffIr) -> Result<(), AbilityIrError> {
    match eff {
        EffIr::Empty | EffIr::Pass => Ok(()),
        EffIr::Flow {
            flow_id,
            env,
            inserts,
        } => {
            for banned in [
                "begin",
                "determine",
                "apply",
                "after",
                "inserts",
                "on_begin",
                "on_determine",
                "on_success",
                "on_fail",
                "on_fail_by_each",
                "st7",
                "st7_plan",
                "enemies_at",
                "investigators_at",
            ]
            {
                if env.contains_key(banned) {
                    return Err(AbilityIrError::NestEnvBadRef(banned.into()));
                }
            }
            // attack-damage Fold = expanded RegistrationTemplate fields;
            // ban factory-name sugar (07 §5.4.2b compile-expand lasting_modifier).
            if flow_id == "seq.effect.register" {
                if let Some(EnvValue::Str(tpl)) = env.get("template") {
                    if tpl == "attack_damage_bonus_this_test" {
                        return Err(AbilityIrError::Serde(
                            "attack_damage Fold must expand RegistrationTemplate (plan_kind/op/value/duration); ban template attack_damage_bonus_this_test"
                                .into(),
                        ));
                    }
                }
                // Numeric Fold amount is Int or Val. Dynamic reads use value_bind
                // (QueryQty id), same idea as difficulty_bind — not a skill/status
                // name stuffed into value.
                if matches!(env.get("value"), Some(EnvValue::Str(_))) {
                    return Err(AbilityIrError::Serde(
                        "seq.effect.register env.value must be Int or Val; dynamic amounts use value_bind (QueryQty)"
                            .into(),
                    ));
                }
                if let Some(bind) = env.get("value_bind") {
                    match bind {
                        EnvValue::Str(id) if is_value_bind_query(id) => {}
                        _ => {
                            return Err(AbilityIrError::Serde(
                                "seq.effect.register env.value_bind must be a QueryQty id"
                                    .into(),
                            ));
                        }
                    }
                }
            }
            if flow_id == "seq.skill_test" {
                // 21 §3.2: attack / evade keep implicit target Asks (multiple legal enemies).
                // Investigation with only the controller's current location stamps env.location
                // (`location_of` controller) and does not Ask. A location Ask stays only when the
                // card actually lets the player choose among locations.
                match env.get("test_kind").and_then(|v| match v {
                    EnvValue::Str(s) => Some(s.as_str()),
                    _ => None,
                }) {
                    Some("attack") | Some("evasion_attempt") => {
                        if !env.contains_key("enemy") {
                            return Err(AbilityIrError::Serde(
                                "skill_test test_kind attack/evasion_attempt must stamp env.enemy (implicit target Ask; 21 §3.2)"
                                    .into(),
                            ));
                        }
                    }
                    Some("investigation") => {
                        if !env.contains_key("location") {
                            return Err(AbilityIrError::Serde(
                                "skill_test test_kind investigation must stamp env.location (controller current location; no single-candidate Ask)"
                                    .into(),
                            ));
                        }
                    }
                    _ => {}
                }
                validate_skill_test_inserts(inserts)?;
            } else if !inserts.is_empty() {
                return Err(AbilityIrError::Serde(
                    "flow.inserts only on flow_id seq.skill_test".into(),
                ));
            }
            validate_cast_flow_env(flow_id, env)?;
            Ok(())
        }
        EffIr::Seq(xs) => {
            if xs.len() < 2 {
                return Err(AbilityIrError::SeqTooShort);
            }
            // THIS_SKILL_TEST Register before skill_test = dangling "this".
            for window in xs.windows(2) {
                if is_this_skill_test_register(&window[0])
                    && is_skill_test_flow(&window[1])
                {
                    return Err(AbilityIrError::Serde(
                        "THIS_SKILL_TEST register must insert at seq.skill_test after_st_1_frame, not as prior Seq sibling"
                            .into(),
                    ));
                }
            }
            for x in xs {
                validate_eff(x)?;
            }
            Ok(())
        }
        EffIr::Then { before, then } => {
            validate_seq_group(before)?;
            validate_seq_group(then)
        }
        EffIr::And { left, right } => {
            validate_seq_group(left)?;
            validate_seq_group(right)
        }
        EffIr::If {
            pred,
            then,
            else_branch,
        } => {
            validate_cond(pred)?;
            validate_eff(then)?;
            validate_eff(else_branch)
        }
        EffIr::Repeat { body, .. } => validate_effect_body(body),
        EffIr::Ask {
            bind_key,
            candidates,
            max_total,
            cont,
            ..
        } => {
            if bind_key.is_empty() {
                return Err(AbilityIrError::AskEmptyBind);
            }
            if let Some(n) = max_total {
                if *n < 0 {
                    return Err(AbilityIrError::Serde(
                        "ask max_total must be >= 0".into(),
                    ));
                }
            }
            validate_candidates(candidates)?;
            validate_eff(cont)
        }
    }
}

fn validate_filter(f: &CandidateFilter) -> Result<(), AbilityIrError> {
    if let Some(at) = &f.at {
        validate_val(at)?;
    }
    if let Some(ob) = &f.owned_by {
        validate_val(ob)?;
    }
    if let Some(cb) = &f.controlled_by {
        validate_val(cb)?;
    }
    if let Some(ot) = &f.other_than {
        validate_val(ot)?;
    }
    if let Some(ew) = &f.engaged_with {
        validate_val(ew)?;
    }
    if let Some(inn) = &f.r#in {
        validate_val(inn)?;
    }
    if f.entity == FilterEntity::AmountLeg {
        match f.r#in.as_ref() {
            None => {
                return Err(AbilityIrError::Serde(
                    "ask candidates filter entity amount_leg requires in (assigned AmountPlan legs)"
                        .into(),
                ));
            }
            Some(Val::Step(StepField::Subjects)) => {
                return Err(AbilityIrError::Serde(
                    "ask candidates filter entity amount_leg cannot use in: step.subjects (recipients ≠ assigned amounts)"
                        .into(),
                ));
            }
            Some(_) => {}
        }
    }
    Ok(())
}

fn validate_keyed_filter(f: &KeyedSetFilter) -> Result<(), AbilityIrError> {
    if let Some(at) = &f.at {
        validate_val(at)?;
    }
    if let Some(ob) = &f.owned_by {
        validate_val(ob)?;
    }
    if let Some(cb) = &f.controlled_by {
        validate_val(cb)?;
    }
    if let Some(ot) = &f.other_than {
        validate_val(ot)?;
    }
    if let Some(ew) = &f.engaged_with {
        validate_val(ew)?;
    }
    if let Some(inn) = &f.r#in {
        validate_val(inn)?;
    }
    Ok(())
}

fn validate_candidates(c: &CandidatesIr) -> Result<(), AbilityIrError> {
    match c {
        CandidatesIr::Options(opts) => {
            if opts.is_empty() || opts.iter().any(|o| o.is_empty()) {
                return Err(AbilityIrError::Serde(
                    "ask candidates.options must be non-empty ids".into(),
                ));
            }
            Ok(())
        }
        CandidatesIr::Filter(f) => validate_filter(f),
        CandidatesIr::AnyOf(filters) => {
            if filters.is_empty() {
                return Err(AbilityIrError::Serde(
                    "ask candidates.any_of must be non-empty".into(),
                ));
            }
            for f in filters {
                validate_filter(f)?;
            }
            Ok(())
        }
    }
}

/// Canonical 12004 Joe Diamond reaction IR (schema §9).
pub const JOE_12004_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.skill_test.st_6_determine",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "success": true
      },
      {
        "test_kind": "investigation"
      }
    ]
  },
  "limit": {
    "once_per": "round"
  },
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw.investigator",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// 01088 Emergency Cache — play AbilitySpecIr (event body only).
///
/// Event Resolve shell (limbo → effect → `finalize_limbo_discard`) is **kind-driven
/// policy** for `ability_kind=play` + event cardtype — not a second IR shape and not
/// encoded in this JSON.
///
/// Non-fast Play's 1 action + printed resource cost are the **Play channel**
/// (FoldCost) — **not** [`AbilitySpecIr::costs`]. `costs` holds perform-colon
/// additional fees only (exhaust / spend uses / discard / FAQ additional action…).
pub const EMERGENCY_CACHE_01088_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.gain_resource",
        "env": {
          "amount": 3,
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// NotZ reprint stub **12089** `duplicate_of` **01088** — same play AbilitySpecIr tree.
pub const EMERGENCY_CACHE_12089_PLAY_JSON: &str = EMERGENCY_CACHE_01088_PLAY_JSON;

/// Revised Core reprint **01588** `duplicate_of` **01088** — same play AbilitySpecIr tree.
pub const EMERGENCY_CACHE_01588_PLAY_JSON: &str = EMERGENCY_CACHE_01088_PLAY_JSON;

/// === Revised Core R1 — simplest player plays (rcore ids) ===

/// 01557 Hot Streak — play: gain 10 resources (printed cost 3).
pub const HOT_STREAK_01557_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.gain_resource",
        "env": {
          "amount": 10,
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// 01693 Emergency Cache (rcore upgrade / bota 02194) — gain 3 resources **and** draw 1 card.
///
/// Paper **And** → [`EffIr::And`] joining two [`SeqGroup`]s (Effects multi-aspect After priority).
/// Left group: gain [`EffIr::Flow`]; right group: draw [`EffIr::Flow`] (opens timing).
pub const EMERGENCY_CACHE_01693_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "and": {
        "left": {
          "flow": {
            "flow_id": "seq.effect.gain_resource",
            "env": {
              "amount": 3,
              "investigator": "controller"
            }
          }
        },
        "right": {
          "flow": {
            "flow_id": "seq.draw.investigator",
            "env": {
              "amount": 1,
              "investigator": "controller"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01564 Drawn to the Flame — draw top encounter. **Then,** discover 2 clues here.
///
/// Printed **Then** → [`EffIr::Then`] joining two [`SeqGroup`]s (`before` / `then`).
/// Front group: draw [`EffIr::Flow`]; post group: discover [`EffIr::Flow`] (§4.0.5).
/// Afters from draw wait until after the discover group.
pub const DRAWN_TO_THE_FLAME_01564_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "then": {
        "before": {
          "flow": {
            "flow_id": "seq.draw.encounter",
            "env": {
              "amount": 1
            }
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.effect.discover_clue",
            "env": {
              "amount": 2,
              "investigator": "controller",
              "location": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    }
  ]
}"#;

/// 01537 Working a Hunch — Fast play during your turn: discover 1 clue here.
///
/// Fast → Play channel charges **no** action; printed resource is channel FoldCost
/// (not AbilitySpec.costs).
/// *Play only during your turn* → `Eq(controller, active_investigator)` (not `always`).
pub const WORKING_A_HUNCH_01537_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_window",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "ref": "controller"
      },
      {
        "ref": "active_investigator"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discover_clue",
        "env": {
          "amount": 1,
          "investigator": "controller",
          "location": {
            "location_of": {
              "ref": "controller"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01522 Evidence! — Fast play after you defeat an enemy: discover 1 clue here.
///
/// "You defeat" = controller of the **card that caused this threshold crossing**
/// == ability controller. `damage_cap` has two paths: damage_write vs health_change;
/// `cause_source` is the damage-writer **or** the health-changer for that crossing
/// (not merely prior damage). Cond =
/// `Eq(controller_of(step:cause_source), ref:controller)`. **Not** `performing_is`
/// / `always`.
pub const EVIDENCE_01522_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.enemy.defeat",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "controller_of": {
          "step": "cause_source"
        }
      },
      {
        "ref": "controller"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discover_clue",
        "env": {
          "amount": 1,
          "investigator": "controller",
          "location": {
            "location_of": {
              "ref": "controller"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01552 Sneak Attack — deal 2 damage to an exhausted enemy at your location.
pub const SNEAK_ATTACK_01552_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "01552:exhausted_enemy",
        "kind": "target_entity",
        "bind_key": "picked_enemy",
        "cont": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "damage",
              "amount": 2,
              "target": "memory:picked_enemy"
            }
          }
        },
        "candidates": {
          "filter": {
            "entity": "enemy",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            },
            "exhausted": true
          }
        }
      }
    }
  ]
}"#;

/// === Revised Core R2 — easy player + NotZ location leaves ===

/// 01526 Extra Ammunition — place 3 ammo on a Firearm **controlled by** an
/// investigator at your location. Use [`CandidateFilter::controlled_by`] (dynamic
/// control), **not** [`CandidateFilter::owned_by`] (deck ownership). Location-only
/// `at` is also insufficient (assets can sit at a location without a player controller).
pub const EXTRA_AMMUNITION_01526_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "01526:firearm",
        "kind": "target_entity",
        "bind_key": "picked_firearm",
        "cont": {
          "flow": {
            "flow_id": "seq.effect.place_token",
            "env": {
              "token": "ammo",
              "amount": 3,
              "target": "memory:picked_firearm"
            }
          }
        },
        "candidates": {
          "filter": {
            "entity": "card",
            "card_types": [
              "asset"
            ],
            "traits": [
              "Firearm"
            ],
            "controlled_by": {
              "each_in": {
                "matching": {
                  "entity": "investigator",
                  "at": {
                    "location_of": {
                      "ref": "controller"
                    }
                  }
                }
              }
            }
          }
        }
      }
    }
  ]
}"#;

/// 01543 Cryptic Research — Fast during your turn: choose investigator here → draw 3.
///
/// *Play only during your turn* → `Eq(controller, active_investigator)` (not `always`).
pub const CRYPTIC_RESEARCH_01543_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_window",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "ref": "controller"
      },
      {
        "ref": "active_investigator"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "01543:investigator",
        "kind": "target_entity",
        "bind_key": "picked_investigator",
        "cont": {
          "flow": {
            "flow_id": "seq.draw.investigator",
            "env": {
              "amount": 3,
              "investigator": "memory:picked_investigator"
            }
          }
        },
        "candidates": {
          "filter": {
            "entity": "investigator",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        }
      }
    }
  ]
}"#;

/// 01546 Pickpocketing — after you evade: exhaust → draw 1.
pub const PICKPOCKETING_01546_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.effect.evade",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "step": "actor"
      },
      {
        "ref": "controller"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw.investigator",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// 01575 Rabbit's Foot — *After you fail a skill test, exhaust …: Draw 1.*
///
/// 失败 *After* → **`(seq.skill_test.st_6_determine, AFTER)`**（可拆 ST.6；
/// 勿整段 `seq.skill_test` AFTER ≈ ST.8，勿 `ST_6_DETERMINE` 砖槽）。
/// "you fail" = performing is controller ∧ success false. Exhaust is structured
/// Pay flow `seq.effect.exhaust` @ source — not a separate CostIr AST.
pub const RABBITS_FOOT_01575_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.skill_test.st_6_determine",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "success": false
      },
      {
        "performing_is": "controller"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw.investigator",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// 01126 Southside — `[action]` Draw 3 cards (once per game).
pub const SOUTHSIDE_01126_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": {
    "once_per": "game"
  },
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw.investigator",
        "env": {
          "amount": 3,
          "investigator": "triggerer"
        }
      }
    }
  ]
}"#;

/// 01128 St. Mary's Hospital — `[action]` Heal 3 damage (once per game).
pub const ST_MARYS_01128_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": {
    "once_per": "game"
  },
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.heal",
        "env": {
          "kind": "damage",
          "amount": 3,
          "investigator": "triggerer"
        }
      }
    }
  ]
}"#;

/// 01130 Downtown — `[action]` Gain 3 resources (once per game).
///
/// Location has no controller; *you* = `triggerer` (ability fire initiator).
pub const DOWNTOWN_01130_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": {
    "once_per": "game"
  },
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.gain_resource",
        "env": {
          "amount": 3,
          "investigator": "triggerer"
        }
      }
    }
  ]
}"#;

/// 01131 Downtown — `[action]` Heal 3 horror (once per game).
pub const DOWNTOWN_01131_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": {
    "once_per": "game"
  },
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.heal",
        "env": {
          "kind": "horror",
          "amount": 3,
          "investigator": "triggerer"
        }
      }
    }
  ]
}"#;

/// 01113 Attic — Forced after you enter: take 1 horror.
pub const ATTIC_01113_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject_kind"
          },
          {
            "lit": "investigator"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "destination"
          },
          {
            "location_of": {
              "ref": "source"
            }
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "horror",
          "amount": 1,
          "target": {
            "step": "subject"
          }
        }
      }
    }
  ]
}"#;

/// 01114 Cellar — Forced after you enter: take 1 damage.
pub const CELLAR_01114_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject_kind"
          },
          {
            "lit": "investigator"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "destination"
          },
          {
            "location_of": {
              "ref": "source"
            }
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "damage",
          "amount": 1,
          "target": {
            "step": "subject"
          }
        }
      }
    }
  ]
}"#;

/// === Revised Core R3 — fight / cancel / revelation / location leaves ===

/// 01551 Backstab — bold **Fight.** → `action_type` only; effects =
/// Ask (21 §3.2 implicit fight target — cannot omit) → unified `skill_test`
/// (`flow_id`+`env`, `enemy:memory:picked_enemy`) with:
/// - `on_begin` (ST.1): expanded Register FoldStat THIS_SKILL_TEST
/// - ST.7 `on_success`: deal base 1 to `memory:picked_enemy` (Fold query @ deal)
/// **Ban** prior-sibling register; factory sugar; deal damage_bonus; amount 3;
/// `seq.action.fight`. Skill test ≠ Fold.
pub const BACKSTAB_01551_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "action_type": "fight",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "01551:implicit_attack",
        "kind": "target_entity",
        "bind_key": "picked_enemy",
        "candidates": {
          "filter": {
            "entity": "enemy",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        },
        "cont": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "agility",
              "test_kind": "attack",
              "investigator": "controller",
              "enemy": "memory:picked_enemy"
            },
            "inserts": [
              {
                "at": "after_st_1_frame",
                "body": [
                  {
                    "flow": {
                      "flow_id": "seq.effect.register",
                      "env": {
                        "bearer": "controller",
                        "lifetime": "duration",
                        "duration": "this_skill_test",
                        "plan_kind": "attack_damage",
                        "op": "add",
                        "value": 2,
                        "apply_mode": "consume_choose_one_leg"
                      }
                    }
                  }
                ]
              },
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": true
                      },
                      "then": {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "damage",
                            "amount": 1,
                            "enemy": "memory:picked_enemy",
                            "investigator": "controller"
                          }
                        }
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            ]
          }
        }
      }
    }
  ]
}"#;

/// 01579 "Look what I found!" — Fast after fail with fail_by ≤2 while investigating: discover 2.
/// Cond = failed ∧ investigation ∧ performing ∧ fail_by≤2；**无** fail_by≥1 地板。
/// `fail_by` 须来自有意义差值（数值失败 / 自动失败视技能为 0）；只改成败时 fail_by 无意义、不得冒充。
///
/// 纸面 *After* = **检定第六步**。检定信封可拆：hook =
/// **`(seq.skill_test.st_6_determine, AFTER)`** — 槽用信封 **AFTER**，flow 钉
/// [`crate::skill_test::SKILL_TEST_ST_6_DETERMINE`]。**禁止** `(seq.skill_test, AFTER)`
///（整段收尾 ≈ ST.8）；勿用 `HookSlot::ST_6_DETERMINE` 砖槽顶替可拆 flow。
pub const LOOK_WHAT_I_FOUND_01579_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.skill_test.st_6_determine",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "success": false
      },
      {
        "test_kind": "investigation"
      },
      {
        "performing_is": "controller"
      },
      {
        "cmp": {
          "left": {
            "step": "fail_by"
          },
          "op": "le",
          "right": {
            "lit": 2
          }
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discover_clue",
        "env": {
          "amount": 2,
          "investigator": "controller",
          "location": {
            "location_of": {
              "ref": "controller"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01597 Paranoia — revelation: discard all resources.
pub const PARANOIA_01597_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.lose_resources",
        "env": {
          "all": "true",
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// 01523 Dodge — Fast when enemy **would** attack investigator at your location: Cancel.
///
/// Cancel-attack mounts **`(seq.enemy.attack, WOULD)`** (PreImpact), same as
/// **12026** Counterattack; WHEN is too late (after initiate impact).
pub const DODGE_01523_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.enemy.attack",
    "slot": "simultaneous", "timing_word": "would"
  },
  "condition": {
    "eq": [
      {
        "location_of": {
          "step": "target"
        }
      },
      {
        "location_of": {
          "ref": "controller"
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.interrupt.cancel",
        "env": {
          "target_kind": "sequence",
          "sequence": "current"
        }
      }
    }
  ]
}"#;

/// 01565 Ward of Protection — Fast when you draw out: Cancel revelation + horror.
///
/// 抽出时 = card already in transit. Live path nests `seq.enter_hand`;
/// simultaneous when is the play window. Revelation stays on resolve.
pub const WARD_OF_PROTECTION_01565_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "simultaneous", "timing_word": "when"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "actor"
          },
          {
            "ref": "controller"
          }
        ]
      },
      {
        "eq": [
          {
            "proj": {
              "of": {
                "step": "subject"
              },
              "field": "card_type"
            }
          },
          {
            "lit": "treachery"
          }
        ]
      },
      {
        "eq": [
          {
            "proj": {
              "of": {
                "step": "subject"
              },
              "field": "is_weakness"
            }
          },
          {
            "lit": false
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "then": {
        "before": {
          "flow": {
            "flow_id": "seq.interrupt.cancel",
            "env": {
              "target_kind": "revelation",
              "card": {
                "step": "subject"
              }
            }
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "horror",
              "amount": 1,
              "target": "controller"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01578 Cunning Distraction — bold **Evade.** → `action_type`; effects = automatic
/// evade all enemies here (no default evasion attempt / `seq.action.evade`).
///
/// Target structure (hard rules): silence-eats attempt → **no** Ask / no
/// `engaged_with` evade-candidate universe. Card text *all enemies at your
/// location* → `env.enemy: each_in{at:location_of(controller)}`
/// (SetSpec; 21 §3.1.4 each≠choose). Kernel param is **`enemy`** (≠ generic
/// `target`; aligns EvadeSpec.enemy_id / skill_test env.enemy).
pub const CUNNING_DISTRACTION_01578_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "action_type": "evade",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.evade",
        "env": {
          "mode": "automatic",
          "enemy": {
            "each_in": {
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          },
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// 01166 Ancient Evils — place 1 doom on current agenda; **Then** threshold advance.
/// [`EffIr::Then`]: only if place CREATED≥1 run `seq.agenda.advance` (threshold only).
/// Place does **not** default-advance; no `may_advance` / `source` env sugar.
pub const ANCIENT_EVILS_01166_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "then": {
        "before": {
          "flow": {
            "flow_id": "seq.effect.place_doom",
            "env": {
              "amount": 1,
              "target": "current_agenda"
            }
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.agenda.advance",
            "env": {}
          }
        }
      }
    }
  ]
}"#;

/// 01162 Grasping Hands — agility (3); ST.7 on_fail: take_damage amount=fail_by (for-each merged).
pub const GRASPING_HANDS_01162_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "agility",
          "difficulty": 3
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.deal",
                      "env": {
                        "kind": "damage",
                        "amount": {
                          "step": "fail_by"
                        },
                        "target": "triggerer"
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

/// 01162 ST.7 merged for-each (FAQ 2.23): single `take_damage` amount=`fail_by`.
pub const GRASPING_HANDS_01162_ST7_FAIL_BY_EACH_JSON: &str = r#"[
  {
    "flow": {
      "flow_id": "seq.effect.deal",
      "env": {
        "kind": "damage",
        "amount": {
          "step": "fail_by"
        },
        "target": "triggerer"
      }
    }
  }
]"#;

/// 01163 Rotting Remains — willpower (3); ST.7 on_fail: take_horror amount=fail_by (for-each merged).
pub const ROTTING_REMAINS_01163_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "difficulty": 3
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.deal",
                      "env": {
                        "kind": "horror",
                        "amount": {
                          "step": "fail_by"
                        },
                        "target": "triggerer"
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

/// 01163 ST.7 merged for-each (FAQ 2.23): single `take_horror` amount=`fail_by`.
pub const ROTTING_REMAINS_01163_ST7_FAIL_BY_EACH_JSON: &str = r#"[
  {
    "flow": {
      "flow_id": "seq.effect.deal",
      "env": {
        "kind": "horror",
        "amount": {
          "step": "fail_by"
        },
        "target": "triggerer"
      }
    }
  }
]"#;

/// 01155 Arkham Woods — action: heal 1 damage **or** 1 horror (once per turn).
pub const ARKHAM_WOODS_01155_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": {
    "once_per": "turn"
  },
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "01155:heal",
        "kind": "choose_branch",
        "bind_key": "heal_choice",
        "cont": {
          "if": {
            "pred": {
              "eq": [
                {
                  "memory": {
                    "key": "heal_choice"
                  }
                },
                {
                  "lit": "damage"
                }
              ]
            },
            "then": {
              "flow": {
                "flow_id": "seq.effect.heal",
                "env": {
                  "kind": "damage",
                  "amount": 1,
                  "investigator": "triggerer"
                }
              }
            },
            "else": {
              "flow": {
                "flow_id": "seq.effect.heal",
                "env": {
                  "kind": "horror",
                  "amount": 1,
                  "investigator": "triggerer"
                }
              }
            }
          }
        },
        "candidates": {
          "options": [
            "damage",
            "horror"
          ]
        }
      }
    }
  ]
}"#;

/// === Revised Core R4 — weapons / allies / signature play leaves ===

/// 01516 .45 Automatic — spend ammo: Fight +1 combat / +1 damage (expanded FoldStat on_begin).
pub const AUTOMATIC_45_01516_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "action_type": "fight",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_token",
        "env": {
          "token": "ammo",
          "amount": 1,
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "01516:implicit_attack",
        "kind": "target_entity",
        "bind_key": "picked_enemy",
        "candidates": {
          "filter": {
            "entity": "enemy",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        },
        "cont": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "combat",
              "test_kind": "attack",
              "investigator": "controller",
              "enemy": "memory:picked_enemy"
            },
            "inserts": [
              {
                "at": "after_st_1_frame",
                "body": [
                  {
                    "flow": {
                      "flow_id": "seq.effect.register",
                      "env": {
                        "bearer": "controller",
                        "lifetime": "duration",
                        "duration": "this_skill_test",
                        "stat": "skill_combat",
                        "op": "add",
                        "value": 1
                      }
                    }
                  },
                  {
                    "flow": {
                      "flow_id": "seq.effect.register",
                      "env": {
                        "bearer": "controller",
                        "lifetime": "duration",
                        "duration": "this_skill_test",
                        "plan_kind": "attack_damage",
                        "op": "add",
                        "value": 1,
                        "apply_mode": "consume_choose_one_leg"
                      }
                    }
                  }
                ]
              },
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": true
                      },
                      "then": {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "damage",
                            "amount": 1,
                            "investigator": "controller",
                            "enemy": "memory:picked_enemy"
                          }
                        }
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            ]
          }
        }
      }
    }
  ]
}"#;

/// 01586 Knife — Fight +1 combat (expanded FoldStat on_begin).
pub const KNIFE_01586_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "action_type": "fight",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "01586:implicit_attack_0",
        "kind": "target_entity",
        "bind_key": "picked_enemy",
        "candidates": {
          "filter": {
            "entity": "enemy",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        },
        "cont": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "combat",
              "test_kind": "attack",
              "investigator": "controller",
              "enemy": "memory:picked_enemy"
            },
            "inserts": [
              {
                "at": "after_st_1_frame",
                "body": [
                  {
                    "flow": {
                      "flow_id": "seq.effect.register",
                      "env": {
                        "bearer": "controller",
                        "lifetime": "duration",
                        "duration": "this_skill_test",
                        "stat": "skill_combat",
                        "op": "add",
                        "value": 1
                      }
                    }
                  }
                ]
              },
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": true
                      },
                      "then": {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "damage",
                            "amount": 1,
                            "investigator": "controller",
                            "enemy": "memory:picked_enemy"
                          }
                        }
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            ]
          }
        }
      }
    }
  ]
}"#;

/// 01586 Knife — Discard Knife: Fight +2 combat / +1 damage (expanded FoldStat on_begin).
pub const KNIFE_01586_ACTION_DISCARD_JSON: &str = r#"{
  "ability_id": "action:1",
  "ability_kind": "action",
  "action_type": "fight",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "01586:implicit_attack_1",
        "kind": "target_entity",
        "bind_key": "picked_enemy",
        "candidates": {
          "filter": {
            "entity": "enemy",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        },
        "cont": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "combat",
              "test_kind": "attack",
              "investigator": "controller",
              "enemy": "memory:picked_enemy"
            },
            "inserts": [
              {
                "at": "after_st_1_frame",
                "body": [
                  {
                    "flow": {
                      "flow_id": "seq.effect.register",
                      "env": {
                        "bearer": "controller",
                        "lifetime": "duration",
                        "duration": "this_skill_test",
                        "stat": "skill_combat",
                        "op": "add",
                        "value": 2
                      }
                    }
                  },
                  {
                    "flow": {
                      "flow_id": "seq.effect.register",
                      "env": {
                        "bearer": "controller",
                        "lifetime": "duration",
                        "duration": "this_skill_test",
                        "plan_kind": "attack_damage",
                        "op": "add",
                        "value": 1,
                        "apply_mode": "consume_choose_one_leg"
                      }
                    }
                  }
                ]
              },
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": true
                      },
                      "then": {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "damage",
                            "amount": 1,
                            "investigator": "controller",
                            "enemy": "memory:picked_enemy"
                          }
                        }
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            ]
          }
        }
      }
    }
  ]
}"#;

/// 01587 Flashlight — spend supply: **Investigate.**; location −2 shroud
/// for this investigation.
///
/// Bold Investigate → `action_type` only; effects = `skill_test` (location =
/// `location_of` controller; no single-candidate Ask) with:
/// - `on_begin` (ST.1): expanded Register FoldStat SHROUD −2 · THIS_SKILL_TEST
/// - ST.7 `on_success`: discover 1
/// **Ban** `shroud_modifier` env sugar; `seq.action.investigate`.
pub const FLASHLIGHT_01587_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "action_type": "investigate",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_token",
        "env": {
          "token": "supply",
          "amount": 1,
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "intellect",
          "test_kind": "investigation",
          "investigator": "controller",
          "location": {
            "location_of": {
              "ref": "controller"
            }
          }
        },
        "inserts": [
          {
            "at": "after_st_1_frame",
            "body": [
              {
                "flow": {
                  "flow_id": "seq.effect.register",
                  "env": {
                    "bearer": {
                      "location_of": {
                        "ref": "controller"
                      }
                    },
                    "lifetime": "duration",
                    "duration": "this_skill_test",
                    "stat": "shroud",
                    "op": "sub",
                    "value": 2
                  }
                }
              }
            ]
          },
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.discover_clue",
                      "env": {
                        "amount": 1,
                        "investigator": "controller",
                        "location": {
                          "location_of": {
                            "ref": "controller"
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

/// 01518 Beat Cop — Constant: You get +1 [combat].
///
/// In play only (default Constant zone; card does not name hand/discard/…).
/// `ability_kind: constant` → enter_play / `WHILE_IN_PLAY` mount strategy
/// (same shape as other AbilitySpecIr; ≠ Permanent slot Grant).
/// Body = expanded `seq.effect.register` FoldStat → MOD-Q-SKILL.
/// Ban `buff_type` (Store BuffType discriminant; not card IR).
pub const BEAT_COP_01518_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "while_in_play",
          "stat": "skill_combat",
          "op": "add",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 01518 Beat Cop — free: discard self → 1 damage to an enemy here.
pub const BEAT_COP_01518_FREE_JSON: &str = r#"{
  "ability_id": "free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "01518:enemy",
        "kind": "target_entity",
        "bind_key": "picked_enemy",
        "cont": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "damage",
              "amount": 1,
              "target": "memory:picked_enemy"
            }
          }
        },
        "candidates": {
          "filter": {
            "entity": "enemy",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        }
      }
    }
  ]
}"#;

/// 01576 Stray Cat — free: discard self → automatically evade a non-Elite enemy here.
///
/// *non-[[Elite]]* → `traits: { "none": ["Elite"] }` — **ban** `elite` / `trait_exclude`.
pub const STRAY_CAT_01576_FREE_JSON: &str = r#"{
  "ability_id": "free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "01576:enemy",
        "kind": "target_entity",
        "bind_key": "picked_enemy",
        "cont": {
          "flow": {
            "flow_id": "seq.effect.evade",
            "env": {
              "mode": "automatic",
              "enemy": "memory:picked_enemy",
              "investigator": "controller"
            }
          }
        },
        "candidates": {
          "filter": {
            "entity": "enemy",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            },
            "traits": { "none": ["Elite"] }
          }
        }
      }
    }
  ]
}"#;

/// 01533 Dr. Milan Christopher — Constant: You get +1 [intellect].
///
/// Same shape as Beat Cop Constant; in play → FoldStat `skill_intellect`.
pub const DR_MILAN_01533_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "while_in_play",
          "stat": "skill_intellect",
          "op": "add",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 01533 Dr. Milan Christopher — after successful investigation: gain 1 resource.
pub const DR_MILAN_01533_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.skill_test.st_6_determine",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "success": true
      },
      {
        "test_kind": "investigation"
      },
      {
        "performing_is": "controller"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.gain_resource",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// 01521 Guard Dog — when an enemy attack deals damage to Guard Dog: 1 damage to attacker.
/// Hook stays on `seq.effect.deal` WHEN (asset may be one assigned leg among many). Cond:
/// `includes(subjects, source)` ∧ `causing_flow == seq.enemy.attack` (multi-hop).
/// **Ban** `eq(target, source)` — affliction frames are multi-leg; `target` is the deal
/// addressed party (often the investigator), not “this card got a leg”.
/// *the attacking enemy* → `enemy: { causing: { land: seq.enemy.attack, step: subject } }` —
/// reverse nest to nearest `seq.enemy.attack` ancestor, read that envelope's subject.
/// Cond eligibility keeps `causing_flow` + subjects. Ban seat `attack_subject`.
pub const GUARD_DOG_01521_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.effect.deal",
    "slot": "simultaneous", "timing_word": "when"
  },
  "condition": {
    "all": [
      {
        "includes": [
          {
            "step": "subjects"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "causing_flow"
          },
          {
            "lit": "seq.enemy.attack"
          }
        ]
      },
      {
        "cmp": {
          "left": {
            "step": "damage"
          },
          "op": "gt",
          "right": {
            "lit": 0
          }
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "damage",
          "amount": 1,
          "target": {
            "causing": {
              "land": {
                "flow_id": "seq.enemy.attack"
              },
              "step": "subject"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01513 Dark Memory — play: place 1 doom; **Then** threshold advance.
pub const DARK_MEMORY_01513_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "then": {
        "before": {
          "flow": {
            "flow_id": "seq.effect.place_doom",
            "env": {
              "amount": 1,
              "target": "current_agenda"
            }
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.agenda.advance",
            "env": {}
          }
        }
      }
    }
  ]
}"#;

/// 01513 Dark Memory — Forced at end of your turn if in hand: reveal it and take 2 horror.
pub const DARK_MEMORY_01513_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "active_zone": "hand",
  "hook": {
    "flow_id": "seq.turn.end",
    "slot": "simultaneous", "timing_word": "when"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "zone_of": {
              "ref": "source"
            }
          },
          {
            "lit": "hand"
          }
        ]
      },
      {
        "eq": [
          {
            "ref": "controller"
          },
          {
            "ref": "active_investigator"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "and": {
        "left": {
          "flow": {
            "flow_id": "seq.effect.reveal",
            "env": {
              "card": {
                "ref": "source"
              }
            }
          }
        },
        "right": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "horror",
              "amount": 2,
              "target": "controller"
            }
          }
        }
      }
    }
  ]
}"#;

/// === Revised Core R5 — thirteen replacement cards (01683–01695; 01693 in R1) ===

/// 01683 First Aid — spend supply: heal 1 damage **and** 1 horror from investigator/Ally here.
///
/// Empty-supplies discard is Uses definition / kernel (not this AbilitySpec).
pub const FIRST_AID_01683_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_token",
        "env": {
          "token": "supply",
          "amount": 1,
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "01683:heal_target",
        "kind": "target_entity",
        "bind_key": "heal_target",
        "cont": {
          "and": {
            "left": {
              "flow": {
                "flow_id": "seq.effect.heal",
                "env": {
                  "kind": "damage",
                  "amount": 1,
                  "target": "memory:heal_target"
                }
              }
            },
            "right": {
              "flow": {
                "flow_id": "seq.effect.heal",
                "env": {
                  "kind": "horror",
                  "amount": 1,
                  "target": "memory:heal_target"
                }
              }
            }
          }
        },
        "candidates": {
          "any_of": [
            {
              "entity": "investigator",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            },
            {
              "entity": "card",
              "card_types": [
                "asset"
              ],
              "traits": [
                "Ally"
              ],
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          ]
        }
      }
    }
  ]
}"#;

/// 01684 "I've had worse…" — Fast when you would take damage/horror:
/// cancel ≤5 assigned points, Then gain that many resources.
///
/// Translation writes the named flow **`seq.effect.cancel_damage_horror`**
/// (cancel damage/horror). The handler unwraps to reducing already-assigned
/// points; that unwrap is **not** written in IR. **Not** kernel
/// [`seq.interrupt.cancel`] and not IMPACT.
///
/// Same Ask **`assign_amount`** + structured [`CandidateFilter`] as other multi-target cards.
/// PI universe = current AmountPlan **assigned amounts** (`entity: amount_leg`,
/// `in: step.legs`), **not** recipients (`step.subjects`). FAQ 2.12: *dealt to you*
/// includes cards you control → `controlled_by: controller`. AmountPlan Assign
/// confirms cancel quantities. Ask **`max_total: 5`** is the *up to 5* cap
/// (**not** flow env). **No** card-specific `candidates.assigned`.
/// Envelope env: `amount_plan` / `bind_cancelled` only. Handler reads assigned
/// legs from the current frame and reduces the bound shares; **no** `legs: {step: legs}` copy.
///
/// Hook `seq.effect.deal` WOULD — timing word would on the simultaneous beat, after Assign, before Apply.
/// Assign PI itself is not a listenable beat. `step.legs` must be readable before the when beat opens.
pub const IVE_HAD_WORSE_01684_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.effect.deal",
    "slot": "simultaneous", "timing_word": "would"
  },
  "condition": {
    "eq": [
      {
        "step": "target"
      },
      {
        "ref": "controller"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "then": {
        "before": {
          "ask": {
            "ask_id": "01684:cancel_assign",
            "kind": "assign_amount",
            "bind_key": "cancel_shares",
            "max_total": 5,
            "candidates": {
              "filter": {
                "entity": "amount_leg",
                "in": {
                  "step": "legs"
                },
                "controlled_by": {
                  "ref": "controller"
                }
              }
            },
            "cont": {
              "flow": {
                "flow_id": "seq.effect.cancel_damage_horror",
                "env": {
                  "amount_plan": "memory:cancel_shares",
                  "bind_cancelled": "cancelled_amount"
                }
              }
            }
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.effect.gain_resource",
            "env": {
              "amount_plan": "memory:cancelled_amount",
              "investigator": "controller"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01685 Seeking Answers — Investigate; on success assign 2 total clues among here + connecting.
pub const SEEKING_ANSWERS_01685_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "action_type": "investigate",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "intellect",
          "investigator": "controller",
          "test_kind": "investigation",
          "location": {
            "location_of": {
              "ref": "controller"
            }
          }
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "ask": {
                      "ask_id": "01685:clue_assign",
                      "kind": "assign_amount",
                      "bind_key": "clue_shares",
                      "max_total": 2,
                      "candidates": {
                        "any_of": [
                          {
                            "entity": "location",
                            "at": {
                              "location_of": {
                                "ref": "controller"
                              }
                            }
                          },
                          {
                            "entity": "location",
                            "at": {
                              "connecting_to": {
                                "location_of": {
                                  "ref": "controller"
                                }
                              }
                            }
                          }
                        ]
                      },
                      "cont": {
                        "flow": {
                          "flow_id": "seq.replace.instead",
                          "env": {
                            "target_kind": "default_discover_clue",
                            "replacement": "seq.effect.discover_clue",
                            "amount_plan": "memory:clue_shares",
                            "investigator": "controller"
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

/// 01685 ST.7 — assign 2 total clues among location + connecting, then instead-discover shares.
pub const SEEKING_ANSWERS_01685_ST7_ON_SUCCESS_JSON: &str = r#"[
  {
    "ask": {
      "ask_id": "01685:clue_assign",
      "kind": "assign_amount",
      "bind_key": "clue_shares",
      "max_total": 2,
      "candidates": {
        "any_of": [
          {
            "entity": "location",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          },
          {
            "entity": "location",
            "at": {
              "connecting_to": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          }
        ]
      },
      "cont": {
        "flow": {
          "flow_id": "seq.replace.instead",
          "env": {
            "target_kind": "default_discover_clue",
            "replacement": "seq.effect.discover_clue",
            "amount_plan": "memory:clue_shares",
            "investigator": "controller"
          }
        }
      }
    }
  }
]"#;

/// 01687 Lockpicks — exhaust: Investigate; add agility to skill value; if not succeed-by≥2 remove supply.
///
/// Empty-supplies discard is Uses definition / kernel (not this AbilitySpec).
pub const LOCKPICKS_01687_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "action_type": "investigate",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "intellect",
          "investigator": "controller",
          "test_kind": "investigation",
          "location": {
            "location_of": {
              "ref": "controller"
            }
          }
        },
        "inserts": [
          {
            "at": "after_st_1_frame",
            "body": [
              {
                "flow": {
                  "flow_id": "seq.effect.register",
                  "env": {
                    "bearer": "controller",
                    "lifetime": "duration",
                    "duration": "this_skill_test",
                    "stat": "skill_value",
                    "op": "add",
                    "value_bind": "skill_agility"
                  }
                }
              }
            ]
          },
          {
            "at": "after_st_6_after_window",
            "body": [
              {
                "if": {
                  "pred": {
                    "not": {
                      "cmp": {
                        "left": {
                          "step": "succeed_by"
                        },
                        "op": "ge",
                        "right": {
                          "lit": 2
                        }
                      }
                    }
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.remove_token",
                      "env": {
                        "token": "supply",
                        "amount": 1,
                        "card": {
                          "ref": "source"
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          },
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.discover_clue",
                      "env": {
                        "amount": 1,
                        "investigator": "controller",
                        "location": {
                          "location_of": {
                            "ref": "controller"
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

/// 01687 ST.6 — if not succeed by ≥2, remove 1 supply (physical kernel `remove_token`, not Pay spend).
/// `succeed_by` is locked at ST.6 Determine; this is not an ST.7 `after` body.
pub const LOCKPICKS_01687_ST6_ON_DETERMINE_JSON: &str = r#"[
  {
    "if": {
      "pred": {
        "not": {
          "cmp": {
            "left": {
              "step": "succeed_by"
            },
            "op": "ge",
            "right": {
              "lit": 2
            }
          }
        }
      },
      "then": {
        "flow": {
          "flow_id": "seq.effect.remove_token",
          "env": {
            "token": "supply",
            "amount": 1,
            "card": {
              "ref": "source"
            }
          }
        }
      },
      "else": {
        "pass": null
      }
    }
  }
]"#;

/// 01688 .41 Derringer — spend ammo: Fight +2 combat; succeed-by≥1 → +1 damage; once/turn succeed-by≥3 → +1 action.
pub const DERRINGER_41_01688_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "action_type": "fight",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_token",
        "env": {
          "token": "ammo",
          "amount": 1,
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "01688:implicit_attack",
        "kind": "target_entity",
        "bind_key": "picked_enemy",
        "candidates": {
          "filter": {
            "entity": "enemy",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        },
        "cont": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "combat",
              "investigator": "controller",
              "test_kind": "attack",
              "enemy": "memory:picked_enemy"
            },
            "inserts": [
              {
                "at": "after_st_1_frame",
                "body": [
                  {
                    "flow": {
                      "flow_id": "seq.effect.register",
                      "env": {
                        "bearer": "controller",
                        "lifetime": "duration",
                        "duration": "this_skill_test",
                        "stat": "skill_combat",
                        "op": "add",
                        "value": 2
                      }
                    }
                  }
                ]
              },
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": true
                      },
                      "then": {
                        "seq": [
                          {
                            "if": {
                              "pred": {
                                "cmp": {
                                  "left": {
                                    "step": "succeed_by"
                                  },
                                  "op": "ge",
                                  "right": {
                                    "lit": 1
                                  }
                                }
                              },
                              "then": {
                                "flow": {
                                  "flow_id": "seq.effect.register",
                                  "env": {
                                    "bearer": "controller",
                                    "lifetime": "duration",
                                    "duration": "this_skill_test",
                                    "plan_kind": "attack_damage",
                                    "op": "add",
                                    "value": 1,
                                    "apply_mode": "consume_choose_one_leg"
                                  }
                                }
                              },
                              "else": {
                                "pass": null
                              }
                            }
                          },
                          {
                            "flow": {
                              "flow_id": "seq.effect.deal",
                              "env": {
                                "kind": "damage",
                                "amount": 1,
                                "investigator": "controller",
                                "enemy": "memory:picked_enemy"
                              }
                            }
                          },
                          {
                            "if": {
                              "pred": {
                                "cmp": {
                                  "left": {
                                    "step": "succeed_by"
                                  },
                                  "op": "ge",
                                  "right": {
                                    "lit": 3
                                  }
                                }
                              },
                              "then": {
                                "ask": {
                                  "ask_id": "01688:extra_action",
                                  "kind": "choose_branch",
                                  "bind_key": "extra_action_choice",
                                  "cont": {
                                    "if": {
                                      "pred": {
                                        "eq": [
                                          {
                                            "memory": {
                                              "key": "extra_action_choice"
                                            }
                                          },
                                          {
                                            "lit": "take"
                                          }
                                        ]
                                      },
                                      "then": {
                                        "flow": {
                                          "flow_id": "seq.effect.gain_action",
                                          "env": {
                                            "amount": 1,
                                            "investigator": "controller",
                                            "once_per": "turn"
                                          }
                                        }
                                      },
                                      "else": {
                                        "pass": null
                                      }
                                    }
                                  },
                                  "candidates": {
                                    "options": [
                                      "take",
                                      "skip"
                                    ]
                                  }
                                }
                              },
                              "else": {
                                "pass": null
                              }
                            }
                          }
                        ]
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            ]
          }
        }
      }
    }
  ]
}"#;

/// 01688 ST.7 — succeed-by≥1 +1 damage Fold + base deal 1; once/turn succeed-by≥3 may gain 1 action.
pub const DERRINGER_41_01688_ST7_ON_SUCCESS_JSON: &str = r#"[
  {
    "if": {
      "pred": {
        "cmp": {
          "left": {
            "step": "succeed_by"
          },
          "op": "ge",
          "right": {
            "lit": 1
          }
        }
      },
      "then": {
        "flow": {
          "flow_id": "seq.effect.register",
          "env": {
            "bearer": "controller",
            "lifetime": "duration",
            "duration": "this_skill_test",
            "plan_kind": "attack_damage",
            "op": "add",
            "value": 1,
            "apply_mode": "consume_choose_one_leg"
          }
        }
      },
      "else": {
        "pass": null
      }
    }
  },
  {
    "flow": {
      "flow_id": "seq.effect.deal",
      "env": {
        "kind": "damage",
        "amount": 1,
        "investigator": "controller",
        "enemy": "memory:picked_enemy"
      }
    }
  },
  {
    "if": {
      "pred": {
        "cmp": {
          "left": {
            "step": "succeed_by"
          },
          "op": "ge",
          "right": {
            "lit": 3
          }
        }
      },
      "then": {
        "ask": {
          "ask_id": "01688:extra_action",
          "kind": "choose_branch",
          "bind_key": "extra_action_choice",
          "cont": {
            "if": {
              "pred": {
                "eq": [
                  {
                    "memory": {
                      "key": "extra_action_choice"
                    }
                  },
                  {
                    "lit": "take"
                  }
                ]
              },
              "then": {
                "flow": {
                  "flow_id": "seq.effect.gain_action",
                  "env": {
                    "amount": 1,
                    "investigator": "controller",
                    "once_per": "turn"
                  }
                }
              },
              "else": {
                "pass": null
              }
            }
          },
          "candidates": {
            "options": [
              "take",
              "skip"
            ]
          }
        }
      },
      "else": {
        "pass": null
      }
    }
  }
]"#;

/// 01689 Rite of Seeking — spend charge: Investigate with willpower +2; success → +1 additional clue (Fold + base 1).
///
/// Skull/cultist/tablet/elder_thing/auto_fail → lose remaining actions / end turn is deferred
/// (end_turn hook gap).
pub const RITE_OF_SEEKING_01689_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "action_type": "investigate",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_token",
        "env": {
          "token": "charge",
          "amount": 1,
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "investigator": "controller",
          "test_kind": "investigation",
          "location": {
            "location_of": {
              "ref": "controller"
            }
          }
        },
        "inserts": [
          {
            "at": "after_st_1_frame",
            "body": [
              {
                "flow": {
                  "flow_id": "seq.effect.register",
                  "env": {
                    "bearer": "controller",
                    "lifetime": "duration",
                    "duration": "this_skill_test",
                    "stat": "skill_willpower",
                    "op": "add",
                    "value": 2
                  }
                }
              },
              {
                "flow": {
                  "flow_id": "seq.effect.register",
                  "env": {
                    "bearer": "controller",
                    "lifetime": "duration",
                    "duration": "this_skill_test",
                    "plan_kind": "discover_clue_amount",
                    "op": "add",
                    "value": 1
                  }
                }
              }
            ]
          },
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.discover_clue",
                      "env": {
                        "amount": 1,
                        "investigator": "controller",
                        "location": {
                          "location_of": {
                            "ref": "controller"
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

/// 01689 ST.7 — base discover 1 clue (+1 additional folded via `discover_clue_amount` on_begin).
pub const RITE_OF_SEEKING_01689_ST7_ON_SUCCESS_JSON: &str = r#"[
  {
    "flow": {
      "flow_id": "seq.effect.discover_clue",
      "env": {
        "amount": 1,
        "investigator": "controller",
        "location": {
          "location_of": {
            "ref": "controller"
          }
        }
      }
    }
  }
]"#;

/// 01691 Aquinnah — when enemy would attack you: exhaust + 1 horror → replace attack damage onto an enemy here.
///
/// Horror from the attack still applies (printed). Uses PreImpact `WOULD` + `seq.replace.instead` + `step.attack_damage`.
pub const AQUINNAH_01691_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.enemy.attack",
    "slot": "simultaneous", "timing_word": "would"
  },
  "condition": {
    "eq": [
      {
        "step": "target"
      },
      {
        "ref": "controller"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "horror",
          "amount": 1,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "01691:enemy",
        "kind": "target_entity",
        "bind_key": "divert_enemy",
        "candidates": {
          "filter": {
            "entity": "enemy",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        },
        "cont": {
          "flow": {
            "flow_id": "seq.replace.instead",
            "env": {
              "target_kind": "attack_damage",
              "sequence": "current",
              "replacement": "seq.effect.deal",
              "amount": {
                "step": "attack_damage"
              },
              "enemy": "memory:divert_enemy"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01692 Eucatastrophe — Fast on detachable ST.3 reveal WOULD: if token reduces skill value ≤ 0 (or auto_fail), cancel → elder sign.
pub const EUCATASTROPHE_01692_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.skill_test.st_3_reveal",
    "slot": "simultaneous", "timing_word": "would"
  },
  "condition": {
    "all": [
      {
        "performing_is": "controller"
      },
      {
        "any": [
          {
            "eq": [
              {
                "step": "token_kind"
              },
              {
                "lit": "auto_fail"
              }
            ]
          },
          {
            "cmp": {
              "left": {
                "step": "modified_skill_value"
              },
              "op": "le",
              "right": {
                "lit": 0
              }
            }
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.interrupt.cancel",
        "env": {
          "target_kind": "chaos_token",
          "token": {
            "step": "subject"
          },
          "treat_as": "elder_sign"
        }
      }
    }
  ]
}"#;

/// === Revised Core R6 — NotZ encounter continuation (torch → arkham → tentacles) ===

/// 01115 Parlor — `[action]` Resign.
///
/// Lita Parley mounts on **01117** (`LITA_CHANTLER_01117_PARLEY_JSON`); barrier Constant 另案。
pub const PARLOR_01115_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "action_type": "resign",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.resign",
        "env": {
          "investigator": "triggerer"
        }
      }
    }
  ]
}"#;

/// 01121a Predator or Prey? — `[action]` Resign.
pub const PREDATOR_OR_PREY_01121A_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "action_type": "resign",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.resign",
        "env": {
          "investigator": "triggerer"
        }
      }
    }
  ]
}"#;

/// 01122 Time Is Running Short — `[action]` Resign.
///
/// Agenda advance →R2 is scenario framework (not this AbilitySpec).
pub const TIME_IS_RUNNING_SHORT_01122_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "action_type": "resign",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.resign",
        "env": {
          "investigator": "triggerer"
        }
      }
    }
  ]
}"#;

/// 01149 Main Path — `[action]` Resign.
///
/// Woods connectivity is location topology (not AbilitySpec).
pub const MAIN_PATH_01149_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "action_type": "resign",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.resign",
        "env": {
          "investigator": "triggerer"
        }
      }
    }
  ]
}"#;

/// 01124 Your House — `[action]` Draw 1 and gain 1 resource (once per turn).
///
/// Forced "when Ghoul Priest spawns, spawn here instead" is Replace/spawn redirect — deferred.
pub const YOUR_HOUSE_01124_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": {
    "once_per": "turn"
  },
  "costs": [],
  "effects": [
    {
      "and": {
        "left": {
          "flow": {
            "flow_id": "seq.draw.investigator",
            "env": {
              "amount": 1,
              "investigator": "triggerer"
            }
          }
        },
        "right": {
          "flow": {
            "flow_id": "seq.effect.gain_resource",
            "env": {
              "amount": 1,
              "investigator": "triggerer"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01134 Northside — spend 5 resources: gain 2 clues from the token pool (group once per game).
pub const NORTHSIDE_01134_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": {
    "group_once_per": "game"
  },
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_resources",
        "env": {
          "amount": 5,
          "investigator": "triggerer"
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.gain_clue",
        "env": {
          "amount": 2,
          "investigator": "triggerer",
          "source": "token_pool"
        }
      }
    }
  ]
}"#;

/// 01135 Hunting Shadow — revelation: spend 1 clue **or** take 2 damage.
///
/// Peril keyword is a mount (not this AbilitySpec).
pub const HUNTING_SHADOW_01135_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "01135:revelation",
        "kind": "choose_branch",
        "bind_key": "revelation_choice",
        "cont": {
          "if": {
            "pred": {
              "eq": [
                {
                  "memory": {
                    "key": "revelation_choice"
                  }
                },
                {
                  "lit": "spend_clue"
                }
              ]
            },
            "then": {
              "flow": {
                "flow_id": "seq.effect.spend_clue",
                "env": {
                  "amount": 1,
                  "investigator": "triggerer"
                }
              }
            },
            "else": {
              "flow": {
                "flow_id": "seq.effect.deal",
                "env": {
                  "kind": "damage",
                  "amount": 2,
                  "target": "triggerer"
                }
              }
            }
          }
        },
        "candidates": {
          "options": [
            "spend_clue",
            "take_damage"
          ]
        }
      }
    }
  ]
}"#;

/// 01136 False Lead — no clues → Surge; else intellect (4); fail-by-each: place 1 of your clues here.
pub const FALSE_LEAD_01136_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
          "cmp": {
            "left": {
              "char": {
                "of": {
                  "ref": "triggerer"
                },
                "name": "clues"
              }
            },
            "op": "eq",
            "right": {
              "lit": 0
            }
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.effect.register",
            "env": {
              "bearer": "source",
              "lifetime": "duration",
              "duration": "this_revelation",
              "keyword": "surge"
            }
          }
        },
        "else": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "intellect",
              "difficulty": 4
            },
            "inserts": [
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": false
                      },
                      "then": {
                        "flow": {
                          "flow_id": "seq.effect.place_clue",
                          "env": {
                            "amount": {
                              "step": "fail_by"
                            },
                            "from": "triggerer",
                            "to": {
                              "location_of": {
                                "ref": "triggerer"
                              }
                            }
                          }
                        }
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            ]
          }
        }
      }
    }
  ]
}"#;

/// 01136 ST.7 merged for-each (FAQ 2.23): place_clue amount=`fail_by`.
pub const FALSE_LEAD_01136_ST7_FAIL_BY_EACH_JSON: &str = r#"[
  {
    "flow": {
      "flow_id": "seq.effect.place_clue",
      "env": {
        "amount": {
          "step": "fail_by"
        },
        "from": "triggerer",
        "to": {
          "location_of": {
            "ref": "triggerer"
          }
        }
      }
    }
  }
]"#;

/// 01150 Arkham Woods — Forced after enter: willpower (4); fail → 1 damage and 1 horror.
pub const ARKHAM_WOODS_01150_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject_kind"
          },
          {
            "lit": "investigator"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "destination"
          },
          {
            "location_of": {
              "ref": "source"
            }
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "difficulty": 4,
          "investigator": {
            "step": "subject"
          }
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "and": {
                      "left": {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "damage",
                            "amount": 1,
                            "target": {
                              "step": "subject"
                            }
                          }
                        }
                      },
                      "right": {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "horror",
                            "amount": 1,
                            "target": {
                              "step": "subject"
                            }
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

/// 01150 ST.7 on_fail — take 1 damage and 1 horror.
pub const ARKHAM_WOODS_01150_ST7_ON_FAIL_JSON: &str = r#"[
  {
    "and": {
      "left": {
        "flow": {
          "flow_id": "seq.effect.deal",
          "env": {
            "kind": "damage",
            "amount": 1,
            "target": {
              "step": "subject"
            }
          }
        }
      },
      "right": {
        "flow": {
          "flow_id": "seq.effect.deal",
          "env": {
            "kind": "horror",
            "amount": 1,
            "target": {
              "step": "subject"
            }
          }
        }
      }
    }
  }
]"#;

/// 01133 Graveyard — Forced after enter: willpower (3); fail → take 2 horror **or** move to Rivertown.
pub const GRAVEYARD_01133_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject_kind"
          },
          {
            "lit": "investigator"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "destination"
          },
          {
            "location_of": {
              "ref": "source"
            }
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "difficulty": 3,
          "investigator": {
            "step": "subject"
          }
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "ask": {
                      "ask_id": "01133:fail",
                      "kind": "choose_branch",
                      "bind_key": "fail_choice",
                      "cont": {
                        "if": {
                          "pred": {
                            "eq": [
                              {
                                "memory": {
                                  "key": "fail_choice"
                                }
                              },
                              {
                                "lit": "horror"
                              }
                            ]
                          },
                          "then": {
                            "flow": {
                              "flow_id": "seq.effect.deal",
                              "env": {
                                "kind": "horror",
                                "amount": 2,
                                "target": {
                                  "step": "subject"
                                }
                              }
                            }
                          },
                          "else": {
                            "flow": {
                              "flow_id": "seq.effect.move",
                              "env": {
                                "move_kind": "move_to",
                                "subject": {
                                  "step": "subject"
                                },
                                "destination": "01125"
                              }
                            }
                          }
                        }
                      },
                      "candidates": {
                        "options": [
                          "horror",
                          "rivertown"
                        ]
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

/// 01133 ST.7 on_fail — choose take 2 horror **or** move to Rivertown (01125).
pub const GRAVEYARD_01133_ST7_ON_FAIL_JSON: &str = r#"[
  {
    "ask": {
      "ask_id": "01133:fail",
      "kind": "choose_branch",
      "bind_key": "fail_choice",
      "cont": {
        "if": {
          "pred": {
            "eq": [
              {
                "memory": {
                  "key": "fail_choice"
                }
              },
              {
                "lit": "horror"
              }
            ]
          },
          "then": {
            "flow": {
              "flow_id": "seq.effect.deal",
              "env": {
                "kind": "horror",
                "amount": 2,
                "target": {
                  "step": "subject"
                }
              }
            }
          },
          "else": {
            "flow": {
              "flow_id": "seq.effect.move",
              "env": {
                "move_kind": "move_to",
                "subject": {
                  "step": "subject"
                },
                "destination": "01125"
              }
            }
          }
        }
      },
      "candidates": {
        "options": [
          "horror",
          "rivertown"
        ]
      }
    }
  }
]"#;

/// === Revised Core R8 — player events + NotZ encounter enemies/locations (12 IR) ===

/// 01524 Dynamite Blast — choose here or connecting; deal 3 damage to each enemy and investigator there.
pub const DYNAMITE_BLAST_01524_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "01524:location",
        "kind": "target_entity",
        "bind_key": "picked_location",
        "candidates": {
          "any_of": [
            {
              "entity": "location",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            },
            {
              "entity": "location",
              "at": {
                "connecting_to": {
                  "location_of": {
                    "ref": "controller"
                  }
                }
              }
            }
          ]
        },
        "cont": {
          "and": {
            "left": {
              "flow": {
                "flow_id": "seq.effect.deal",
                "env": {
                  "kind": "damage",
                  "amount": 3,
                  "target": {
                    "each_in": {
                      "matching": {
                        "entity": "enemy",
                        "at": {
                          "memory": {
                            "key": "picked_location"
                          }
                        }
                      }
                    }
                  }
                }
              }
            },
            "right": {
              "flow": {
                "flow_id": "seq.effect.deal",
                "env": {
                  "kind": "damage",
                  "amount": 3,
                  "target": {
                    "each_in": {
                      "matching": {
                        "entity": "investigator",
                        "at": {
                          "memory": {
                            "key": "picked_location"
                          }
                        }
                      }
                    }
                  }
                }
              }
            }
          }
        }
      }
    }
  ]
}"#;

/// 01580 Lucky! (0) — Fast when you would fail a skill test: get +2 skill value for that test.
pub const LUCKY_01580_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.skill_test.st_6_determine",
    "slot": "simultaneous", "timing_word": "would"
  },
  "condition": {
    "all": [
      {
        "success": false
      },
      {
        "performing_is": "controller"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "duration",
          "duration": "this_skill_test",
          "stat": "skill_value",
          "op": "add",
          "value": 2
        }
      }
    }
  ]
}"#;

/// 01584 Lucky! (2) — Fast when you would fail a skill test: get +2 skill value for that test; draw 1 card.
pub const LUCKY_01584_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.skill_test.st_6_determine",
    "slot": "simultaneous", "timing_word": "would"
  },
  "condition": {
    "all": [
      {
        "success": false
      },
      {
        "performing_is": "controller"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "duration",
          "duration": "this_skill_test",
          "stat": "skill_value",
          "op": "add",
          "value": 2
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.draw.investigator",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// 01583 Close Call — Fast after non-weakness, non-[[Elite]] enemy here is evaded: shuffle into encounter deck.
pub const CLOSE_CALL_01583_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.effect.evade",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "location_of": {
              "step": "subject"
            }
          },
          {
            "location_of": {
              "ref": "controller"
            }
          }
        ]
      },
      {
        "eq": [
          {
            "proj": {
              "of": {
                "step": "subject"
              },
              "field": "is_weakness"
            }
          },
          {
            "lit": false
          }
        ]
      },
      {
        "not": {
          "includes": [
            {
              "proj": {
                "of": {
                  "step": "subject"
                },
                "field": "traits"
              }
            },
            {
              "lit": "Elite"
            }
          ]
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.zone.move",
        "env": {
          "subject": {
            "step": "subject"
          },
          "destination": "encounter_deck",
          "shuffle": "true"
        }
      }
    }
  ]
}"#;

/// 01137 "Wolf-Man" Drew — Forced when he attacks: heal 1 damage from him.
pub const WOLF_MAN_DREW_01137_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.enemy.attack",
    "slot": "simultaneous", "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.heal",
        "env": {
          "kind": "damage",
          "amount": 1,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01139 Peter Warren — `[action]` Spend 2 clues: Parley. Add Peter Warren to the victory display.
pub const PETER_WARREN_01139_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "action_type": "parley",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_clue",
        "env": {
          "amount": 2,
          "investigator": "triggerer"
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.zone.move",
        "env": {
          "subject": {
            "ref": "source"
          },
          "destination": "victory_display"
        }
      }
    }
  ]
}"#;

/// 01140 Victoria Devereux — `[action]` Spend 5 resources: Parley. Add Victoria Devereux to the victory display.
pub const VICTORIA_DEVEREUX_01140_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "action_type": "parley",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_resources",
        "env": {
          "amount": 5,
          "investigator": "triggerer"
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.zone.move",
        "env": {
          "subject": {
            "ref": "source"
          },
          "destination": "victory_display"
        }
      }
    }
  ]
}"#;

/// 01141 Ruth Turner — Forced after Ruth Turner is evaded: add her to the victory display.
pub const RUTH_TURNER_01141_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.evade",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.zone.move",
        "env": {
          "subject": {
            "ref": "source"
          },
          "destination": "victory_display"
        }
      }
    }
  ]
}"#;

/// 01169 Acolyte — Forced after Acolyte enters play: place 1 doom on it.
pub const ACOLYTE_01169_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.zone.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.place_doom",
        "env": {
          "amount": 1,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01180 Goat Spawn — Forced when Goat Spawn is defeated: each investigator at this location takes 1 horror.
pub const GOAT_SPAWN_01180_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.enemy.defeat",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "horror",
          "amount": 1,
          "target": {
            "each_in": {
              "matching": {
                "entity": "investigator",
                "at": {
                  "location_of": {
                    "ref": "source"
                  }
                }
              }
            }
          }
        }
      }
    }
  ]
}"#;

/// 01181 Young Deep One — Forced after Young Deep One engages you: take 1 horror.
pub const YOUNG_DEEP_ONE_01181_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.engage",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "horror",
          "amount": 1,
          "target": {
            "step": "target"
          }
        }
      }
    }
  ]
}"#;

/// 01151 Arkham Woods — Forced when you move out of this location: test intellect (3); fail → cancel move.
pub const ARKHAM_WOODS_01151_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.move",
    "slot": "simultaneous", "timing_word": "would"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject_kind"
          },
          {
            "lit": "investigator"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "origin"
          },
          {
            "location_of": {
              "ref": "source"
            }
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "intellect",
          "difficulty": 3,
          "investigator": {
            "step": "subject"
          }
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.interrupt.cancel",
                      "env": {
                        "target_kind": "sequence",
                        "sequence": "current"
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;


/// === Revised Core R9 — player assets + weakness enemies (20 IR) ===

/// 01559 Holy Rosary — `constant`.
pub const HOLY_ROSARY_01559_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "while_in_play",
          "stat": "skill_willpower",
          "op": "add",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 01517 Physical Training — `free`×2.
pub const PHYSICAL_TRAINING_01517_FREE_0_JSON: &str = r#"{
  "ability_id": "free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_resources",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "duration",
          "duration": "this_skill_test",
          "stat": "skill_willpower",
          "op": "add",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 01517 Physical Training — `free`×2.
pub const PHYSICAL_TRAINING_01517_FREE_1_JSON: &str = r#"{
  "ability_id": "free:1",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_resources",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "duration",
          "duration": "this_skill_test",
          "stat": "skill_combat",
          "op": "add",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 01534 Hyperawareness — `free`×2.
pub const HYPERAWARENESS_01534_FREE_0_JSON: &str = r#"{
  "ability_id": "free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_resources",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "duration",
          "duration": "this_skill_test",
          "stat": "skill_intellect",
          "op": "add",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 01534 Hyperawareness — `free`×2.
pub const HYPERAWARENESS_01534_FREE_1_JSON: &str = r#"{
  "ability_id": "free:1",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_resources",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "duration",
          "duration": "this_skill_test",
          "stat": "skill_agility",
          "op": "add",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 01549 Hard Knocks — `free`×2.
pub const HARD_KNOCKS_01549_FREE_0_JSON: &str = r#"{
  "ability_id": "free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_resources",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "duration",
          "duration": "this_skill_test",
          "stat": "skill_combat",
          "op": "add",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 01549 Hard Knocks — `free`×2.
pub const HARD_KNOCKS_01549_FREE_1_JSON: &str = r#"{
  "ability_id": "free:1",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_resources",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "duration",
          "duration": "this_skill_test",
          "stat": "skill_agility",
          "op": "add",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 01562 Arcane Studies — `free`×2.
pub const ARCANE_STUDIES_01562_FREE_0_JSON: &str = r#"{
  "ability_id": "free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_resources",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "duration",
          "duration": "this_skill_test",
          "stat": "skill_willpower",
          "op": "add",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 01562 Arcane Studies — `free`×2.
pub const ARCANE_STUDIES_01562_FREE_1_JSON: &str = r#"{
  "ability_id": "free:1",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_resources",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "duration",
          "duration": "this_skill_test",
          "stat": "skill_intellect",
          "op": "add",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 01577 Dig Deep — `free`×2.
pub const DIG_DEEP_01577_FREE_0_JSON: &str = r#"{
  "ability_id": "free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_resources",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "duration",
          "duration": "this_skill_test",
          "stat": "skill_willpower",
          "op": "add",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 01577 Dig Deep — `free`×2.
pub const DIG_DEEP_01577_FREE_1_JSON: &str = r#"{
  "ability_id": "free:1",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_resources",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "duration",
          "duration": "this_skill_test",
          "stat": "skill_agility",
          "op": "add",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 01528 Beat Cop↑ — `constant` + `free`.
pub const BEAT_COP_01528_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "while_in_play",
          "stat": "skill_combat",
          "op": "add",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 01528 Beat Cop↑ — `constant` + `free`.
pub const BEAT_COP_01528_FREE_JSON: &str = r#"{
  "ability_id": "free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "damage",
          "amount": 1,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "01528:enemy",
        "kind": "target_entity",
        "bind_key": "picked_enemy",
        "candidates": {
          "filter": {
            "entity": "enemy",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        },
        "cont": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "damage",
              "amount": 1,
              "target": "memory:picked_enemy"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01519 First Aid — `action`.
pub const FIRST_AID_01519_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_token",
        "env": {
          "token": "supply",
          "amount": 1,
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "01519:investigator",
        "kind": "target_entity",
        "bind_key": "picked_investigator",
        "candidates": {
          "filter": {
            "entity": "investigator",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        },
        "cont": {
          "ask": {
            "ask_id": "01519:heal_kind",
            "kind": "choose_branch",
            "bind_key": "heal_choice",
            "candidates": {
              "options": [
                "damage",
                "horror"
              ]
            },
            "cont": {
              "if": {
                "pred": {
                  "eq": [
                    {
                      "memory": {
                        "key": "heal_choice"
                      }
                    },
                    {
                      "lit": "damage"
                    }
                  ]
                },
                "then": {
                  "flow": {
                    "flow_id": "seq.effect.heal",
                    "env": {
                      "kind": "damage",
                      "amount": 1,
                      "investigator": "memory:picked_investigator"
                    }
                  }
                },
                "else": {
                  "flow": {
                    "flow_id": "seq.effect.heal",
                    "env": {
                      "kind": "horror",
                      "amount": 1,
                      "investigator": "memory:picked_investigator"
                    }
                  }
                }
              }
            }
          }
        }
      }
    }
  ]
}"#;

/// 01530 Magnifying Glass — `constant`.
pub const MAGNIFYING_GLASS_01530_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "test_kind": "investigation"
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "while_in_play",
          "stat": "skill_intellect",
          "op": "add",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 01540 Magnifying Glass↑ — `constant` + `free`.
pub const MAGNIFYING_GLASS_01540_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "test_kind": "investigation"
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "while_in_play",
          "stat": "skill_intellect",
          "op": "add",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 01540 Magnifying Glass↑ — `constant` + `free`.
pub const MAGNIFYING_GLASS_01540_FREE_JSON: &str = r#"{
  "ability_id": "free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "cmp": {
      "left": {
        "char": {
          "of": {
            "location_of": {
              "ref": "controller"
            }
          },
          "name": "clues"
        }
      },
      "op": "eq",
      "right": {
        "lit": 0
      }
    }
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.zone.move",
        "env": {
          "subject": {
            "ref": "source"
          },
          "destination": "hand"
        }
      }
    }
  ]
}"#;

/// 01544 Switchblade — `action` · Fight.
pub const SWITCHBLADE_01544_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "action_type": "fight",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "01544:implicit_attack",
        "kind": "target_entity",
        "bind_key": "picked_enemy",
        "candidates": {
          "filter": {
            "entity": "enemy",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        },
        "cont": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "combat",
              "test_kind": "attack",
              "investigator": "controller",
              "enemy": "memory:picked_enemy"
            },
            "inserts": [
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": true
                      },
                      "then": {
                        "seq": [
                          {
                            "if": {
                              "pred": {
                                "cmp": {
                                  "left": {
                                    "step": "succeed_by"
                                  },
                                  "op": "ge",
                                  "right": {
                                    "lit": 2
                                  }
                                }
                              },
                              "then": {
                                "flow": {
                                  "flow_id": "seq.effect.register",
                                  "env": {
                                    "bearer": "controller",
                                    "lifetime": "duration",
                                    "duration": "this_skill_test",
                                    "plan_kind": "attack_damage",
                                    "op": "add",
                                    "value": 1,
                                    "apply_mode": "consume_choose_one_leg"
                                  }
                                }
                              },
                              "else": {
                                "pass": null
                              }
                            }
                          },
                          {
                            "flow": {
                              "flow_id": "seq.effect.deal",
                              "env": {
                                "kind": "damage",
                                "amount": 1,
                                "investigator": "controller",
                                "enemy": "memory:picked_enemy"
                              }
                            }
                          }
                        ]
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            ]
          }
        }
      }
    }
  ]
}"#;

/// 01547 .41 Derringer — `action` · Fight.
pub const DERRINGER_41_01547_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "action_type": "fight",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_token",
        "env": {
          "token": "ammo",
          "amount": 1,
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "01547:implicit_attack",
        "kind": "target_entity",
        "bind_key": "picked_enemy",
        "candidates": {
          "filter": {
            "entity": "enemy",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        },
        "cont": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "combat",
              "test_kind": "attack",
              "investigator": "controller",
              "enemy": "memory:picked_enemy"
            },
            "inserts": [
              {
                "at": "after_st_1_frame",
                "body": [
                  {
                    "flow": {
                      "flow_id": "seq.effect.register",
                      "env": {
                        "bearer": "controller",
                        "lifetime": "duration",
                        "duration": "this_skill_test",
                        "stat": "skill_combat",
                        "op": "add",
                        "value": 2
                      }
                    }
                  }
                ]
              },
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": true
                      },
                      "then": {
                        "seq": [
                          {
                            "if": {
                              "pred": {
                                "cmp": {
                                  "left": {
                                    "step": "succeed_by"
                                  },
                                  "op": "ge",
                                  "right": {
                                    "lit": 2
                                  }
                                }
                              },
                              "then": {
                                "flow": {
                                  "flow_id": "seq.effect.register",
                                  "env": {
                                    "bearer": "controller",
                                    "lifetime": "duration",
                                    "duration": "this_skill_test",
                                    "plan_kind": "attack_damage",
                                    "op": "add",
                                    "value": 1,
                                    "apply_mode": "consume_choose_one_leg"
                                  }
                                }
                              },
                              "else": {
                                "pass": null
                              }
                            }
                          },
                          {
                            "flow": {
                              "flow_id": "seq.effect.deal",
                              "env": {
                                "kind": "damage",
                                "amount": 1,
                                "investigator": "controller",
                                "enemy": "memory:picked_enemy"
                              }
                            }
                          }
                        ]
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            ]
          }
        }
      }
    }
  ]
}"#;

/// 01545 Burglary — `action` · Investigate.
pub const BURGLARY_01545_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "action_type": "investigate",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "intellect",
          "test_kind": "investigation",
          "investigator": "controller",
          "location": {
            "location_of": {
              "ref": "controller"
            }
          }
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.replace.instead",
                      "env": {
                        "target_kind": "default_discover_clue",
                        "replacement": "seq.effect.gain_resource",
                        "amount": 3,
                        "investigator": "controller"
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

/// 01582 Aquinnah — `reaction` · attack WOULD.
pub const AQUINNAH_01582_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.enemy.attack",
    "slot": "simultaneous", "timing_word": "would"
  },
  "condition": {
    "eq": [
      {
        "step": "target"
      },
      {
        "ref": "controller"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "horror",
          "amount": 1,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "01582:enemy",
        "kind": "target_entity",
        "bind_key": "divert_enemy",
        "candidates": {
          "filter": {
            "entity": "enemy",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            },
            "other_than": {
              "step": "subject"
            }
          }
        },
        "cont": {
          "flow": {
            "flow_id": "seq.replace.instead",
            "env": {
              "target_kind": "attack_damage",
              "sequence": "current",
              "replacement": "seq.effect.deal",
              "amount": {
                "step": "attack_damage"
              },
              "enemy": "memory:divert_enemy"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01527 Police Badge — `constant` + `free`.
pub const POLICE_BADGE_01527_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "while_in_play",
          "stat": "skill_willpower",
          "op": "add",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 01527 Police Badge — `constant` + `free`.
pub const POLICE_BADGE_01527_FREE_JSON: &str = r#"{
  "ability_id": "free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "location_of": {
          "ref": "active_investigator"
        }
      },
      {
        "location_of": {
          "ref": "controller"
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.gain_action",
        "env": {
          "amount": 2,
          "investigator": "active_investigator"
        }
      }
    }
  ]
}"#;

/// 01535 Medical Texts — `action`.
pub const MEDICAL_TEXTS_01535_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "01535:investigator",
        "kind": "target_entity",
        "bind_key": "picked_investigator",
        "candidates": {
          "filter": {
            "entity": "investigator",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        },
        "cont": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "intellect",
              "difficulty": 2,
              "investigator": "controller"
            },
            "inserts": [
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": true
                      },
                      "then": {
                        "flow": {
                          "flow_id": "seq.effect.heal",
                          "env": {
                            "kind": "damage",
                            "amount": 1,
                            "investigator": "memory:picked_investigator"
                          }
                        }
                      },
                      "else": {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "damage",
                            "amount": 1,
                            "target": "memory:picked_investigator"
                          }
                        }
                      }
                    }
                  }
                ]
              }
            ]
          }
        }
      }
    }
  ]
}"#;

/// 01558 Forbidden Knowledge — `free`.
pub const FORBIDDEN_KNOWLEDGE_01558_FREE_JSON: &str = r#"{
  "ability_id": "free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "horror",
          "amount": 1,
          "target": "controller"
        }
      }
    }
  ],
  "effects": [
    {
      "then": {
        "before": {
          "flow": {
            "flow_id": "seq.effect.remove_token",
            "env": {
              "token": "secret",
              "amount": 1,
              "card": {
                "ref": "source"
              }
            }
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.effect.gain_resource",
            "env": {
              "amount": 1,
              "investigator": "controller"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01573 Scavenging — `reaction` · ST.6 AFTER.
pub const SCAVENGING_01573_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.skill_test.st_6_determine",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "success": true
      },
      {
        "test_kind": "investigation"
      },
      {
        "cmp": {
          "left": {
            "step": "succeed_by"
          },
          "op": "ge",
          "right": {
            "lit": 2
          }
        }
      },
      {
        "performing_is": "controller"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "01573:item",
        "kind": "target_entity",
        "bind_key": "picked_item",
        "candidates": {
          "filter": {
            "entity": "card",
            "zones": [
              "discard"
            ],
            "traits": [
              "Item"
            ],
            "owned_by": {
              "ref": "controller"
            }
          }
        },
        "cont": {
          "flow": {
            "flow_id": "seq.zone.move",
            "env": {
              "subject": "memory:picked_item",
              "destination": "hand"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01601 Mob Enforcer — `action` · Parley.
pub const MOB_ENFORCER_01601_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "action_type": "parley",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_resources",
        "env": {
          "amount": 4,
          "investigator": "triggerer"
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01602 Silver Twilight Acolyte — `forced`.
pub const SILVER_TWILIGHT_ACOLYTE_01602_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.enemy.attack",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.place_doom",
        "env": {
          "amount": 1,
          "target": "current_agenda"
        }
      }
    }
  ]
}"#;


/// === Revised Core R10 — skills (9), investigators (5), search/look_at/tome (9) (23 IR) ===

/// 01525 Vicious Blow — `skill` · ST.7.
pub const VICIOUS_BLOW_01525_SKILL_JSON: &str = r#"{
  "ability_id": "skill:0",
  "ability_kind": "skill",
  "hook": {
    "flow_id": "seq.skill_test.st_7_apply",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "success": true
      },
      {
        "test_kind": "attack"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "performing",
          "lifetime": "duration",
          "duration": "this_skill_test",
          "plan_kind": "attack_damage",
          "op": "add",
          "value": 1,
          "apply_mode": "consume_choose_one_leg"
        }
      }
    }
  ]
}"#;

/// 01539 Deduction — `skill` · ST.7.
///
/// Discover 1 at the investigation location. Independent of any instead-assign
/// total (01685 keeps its own `max_total: 2`).
pub const DEDUCTION_01539_SKILL_JSON: &str = r#"{
  "ability_id": "skill:0",
  "ability_kind": "skill",
  "hook": {
    "flow_id": "seq.skill_test.st_7_apply",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "success": true
      },
      {
        "test_kind": "investigation"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discover_clue",
        "env": {
          "amount": 1,
          "investigator": "performing",
          "location": {
            "step": "location"
          }
        }
      }
    }
  ]
}"#;

/// 01553 Opportunist — `skill` · ST.8 WOULD.
pub const OPPORTUNIST_01553_SKILL_JSON: &str = r#"{
  "ability_id": "skill:0",
  "ability_kind": "skill",
  "hook": {
    "flow_id": "seq.skill_test.st_8_end",
    "slot": "simultaneous", "timing_word": "would"
  },
  "condition": {
    "all": [
      {
        "cmp": {
          "left": {
            "step": "succeed_by"
          },
          "op": "ge",
          "right": {
            "lit": 3
          }
        }
      },
      {
        "performing_is": "controller"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.replace.instead",
        "env": {
          "target_kind": "skill_discard",
          "replacement": "seq.zone.move",
          "subject": {
            "ref": "source"
          },
          "destination": "hand"
        }
      }
    }
  ]
}"#;

/// 01567 Fearless — `skill` · ST.7.
pub const FEARLESS_01567_SKILL_JSON: &str = r#"{
  "ability_id": "skill:0",
  "ability_kind": "skill",
  "hook": {
    "flow_id": "seq.skill_test.st_7_apply",
    "slot": "resolve"
  },
  "condition": {
    "success": true
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.heal",
        "env": {
          "kind": "horror",
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// 01581 Survival Instinct — `skill` · ST.7 · **And**.
pub const SURVIVAL_INSTINCT_01581_SKILL_JSON: &str = r#"{
  "ability_id": "skill:0",
  "ability_kind": "skill",
  "hook": {
    "flow_id": "seq.skill_test.st_7_apply",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "success": true
      },
      {
        "test_kind": "evasion_attempt"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "and": {
        "left": {
          "ask": {
            "ask_id": "01581:disengage_may",
            "kind": "choose_branch",
            "bind_key": "disengage_choice",
            "candidates": {
              "options": [
                "disengage",
                "skip"
              ]
            },
            "cont": {
              "if": {
                "pred": {
                  "eq": [
                    {
                      "memory": {
                        "key": "disengage_choice"
                      }
                    },
                    {
                      "lit": "disengage"
                    }
                  ]
                },
                "then": {
                  "flow": {
                    "flow_id": "seq.effect.disengage",
                    "env": {
                      "investigator": "performing",
                      "scope": "each_other_engaged"
                    }
                  }
                },
                "else": {
                  "pass": null
                }
              }
            }
          }
        },
        "right": {
          "ask": {
            "ask_id": "01581:move_may",
            "kind": "choose_branch",
            "bind_key": "move_choice",
            "candidates": {
              "options": [
                "move",
                "skip"
              ]
            },
            "cont": {
              "if": {
                "pred": {
                  "eq": [
                    {
                      "memory": {
                        "key": "move_choice"
                      }
                    },
                    {
                      "lit": "move"
                    }
                  ]
                },
                "then": {
                  "ask": {
                    "ask_id": "01581:destination",
                    "kind": "target_entity",
                    "bind_key": "picked_location",
                    "candidates": {
                      "filter": {
                        "entity": "location",
                        "at": {
                          "connecting_to": {
                            "location_of": {
                              "ref": "performing"
                            }
                          }
                        }
                      }
                    },
                    "cont": {
                      "flow": {
                        "flow_id": "seq.effect.move",
                        "env": {
                          "move_kind": "move",
                          "subject": "performing",
                          "destination": "memory:picked_location"
                        }
                      }
                    }
                  }
                },
                "else": {
                  "pass": null
                }
              }
            }
          }
        }
      }
    }
  ]
}"#;

/// 01589 Guts — `skill` · ST.7.
pub const GUTS_01589_SKILL_JSON: &str = r#"{
  "ability_id": "skill:0",
  "ability_kind": "skill",
  "hook": {
    "flow_id": "seq.skill_test.st_7_apply",
    "slot": "resolve"
  },
  "condition": {
    "success": true
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw.investigator",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// 01590 Perception — `skill` · ST.7.
pub const PERCEPTION_01590_SKILL_JSON: &str = r#"{
  "ability_id": "skill:0",
  "ability_kind": "skill",
  "hook": {
    "flow_id": "seq.skill_test.st_7_apply",
    "slot": "resolve"
  },
  "condition": {
    "success": true
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw.investigator",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// 01591 Overpower — `skill` · ST.7.
pub const OVERPOWER_01591_SKILL_JSON: &str = r#"{
  "ability_id": "skill:0",
  "ability_kind": "skill",
  "hook": {
    "flow_id": "seq.skill_test.st_7_apply",
    "slot": "resolve"
  },
  "condition": {
    "success": true
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw.investigator",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// 01592 Manual Dexterity — `skill` · ST.7.
pub const MANUAL_DEXTERITY_01592_SKILL_JSON: &str = r#"{
  "ability_id": "skill:0",
  "ability_kind": "skill",
  "hook": {
    "flow_id": "seq.skill_test.st_7_apply",
    "slot": "resolve"
  },
  "condition": {
    "success": true
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw.investigator",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// 01501 Roland Banks — `reaction` + `elder_sign`.
pub const ROLAND_BANKS_01501_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.enemy.defeat",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "controller_of": {
          "step": "cause_source"
        }
      },
      {
        "ref": "controller"
      }
    ]
  },
  "limit": {
    "once_per": "round"
  },
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discover_clue",
        "env": {
          "amount": 1,
          "investigator": "controller",
          "location": {
            "location_of": {
              "ref": "controller"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01501 Roland Banks — `reaction` + `elder_sign`.
pub const ROLAND_BANKS_01501_ELDER_SIGN_JSON: &str = r#"{
  "ability_id": "elder_sign:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test.st_4_symbol",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "performing_is": "controller"
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "elder_sign"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "duration",
          "duration": "this_skill_test",
          "stat": "skill_value",
          "op": "add",
          "value": {
            "char": {
              "of": {
                "location_of": {
                  "ref": "controller"
                }
              },
              "name": "clues"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01502 Daisy Walker — `constant` + `elder_sign`.
pub const DAISY_WALKER_01502_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "while_in_play",
          "stat": "additional_action",
          "op": "add",
          "value": 1,
          "restrict_trait": "Tome"
        }
      }
    }
  ]
}"#;

/// 01502 Daisy Walker — `constant` + `elder_sign`.
pub const DAISY_WALKER_01502_ELDER_SIGN_JSON: &str = r#"{
  "ability_id": "elder_sign:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test.st_4_symbol",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "performing_is": "controller"
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "elder_sign"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "duration",
          "duration": "this_skill_test",
          "stat": "skill_value",
          "op": "add",
          "value": 0,
          "on_success_draw_per_trait": "Tome"
        }
      }
    }
  ]
}"#;

/// 01503 "Skids" O'Toole — `free` + `elder_sign`.
pub const SKIDS_OTOOLE_01503_FREE_JSON: &str = r#"{
  "ability_id": "free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "ref": "controller"
      },
      {
        "ref": "active_investigator"
      }
    ]
  },
  "limit": {
    "once_per": "turn"
  },
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_resources",
        "env": {
          "amount": 2,
          "investigator": "controller"
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.gain_action",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// 01503 "Skids" O'Toole — `free` + `elder_sign`.
pub const SKIDS_OTOOLE_01503_ELDER_SIGN_JSON: &str = r#"{
  "ability_id": "elder_sign:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test.st_4_symbol",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "performing_is": "controller"
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "elder_sign"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "duration",
          "duration": "this_skill_test",
          "stat": "skill_value",
          "op": "add",
          "value": 2,
          "on_success_gain_resource": 2
        }
      }
    }
  ]
}"#;

/// 01504 Agnes Baker — `reaction` + `elder_sign`.
pub const AGNES_BAKER_01504_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.effect.deal",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "includes": [
          {
            "step": "subjects"
          },
          {
            "ref": "controller"
          }
        ]
      },
      {
        "cmp": {
          "left": {
            "step": "horror"
          },
          "op": "gt",
          "right": {
            "lit": 0
          }
        }
      }
    ]
  },
  "limit": {
    "once_per": "phase"
  },
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "01504:enemy",
        "kind": "target_entity",
        "bind_key": "picked_enemy",
        "candidates": {
          "filter": {
            "entity": "enemy",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        },
        "cont": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "damage",
              "amount": 1,
              "target": "memory:picked_enemy"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01504 Agnes Baker — `reaction` + `elder_sign`.
pub const AGNES_BAKER_01504_ELDER_SIGN_JSON: &str = r#"{
  "ability_id": "elder_sign:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test.st_4_symbol",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "performing_is": "controller"
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "elder_sign"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "duration",
          "duration": "this_skill_test",
          "stat": "skill_value",
          "op": "add",
          "value_bind": "horror"
        }
      }
    }
  ]
}"#;

/// 01505 Wendy Adams — `reaction` + `elder_sign`.
pub const WENDY_ADAMS_01505_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.skill_test.st_3_reveal",
    "slot": "simultaneous", "timing_word": "would"
  },
  "condition": {
    "performing_is": "controller"
  },
  "limit": {
    "once_per": "round"
  },
  "costs": [
    {
      "ask": {
        "ask_id": "01505:discard_hand",
        "kind": "target_entity",
        "bind_key": "discard_card",
        "candidates": {
          "filter": {
            "entity": "card",
            "zones": [
              "hand"
            ],
            "owned_by": {
              "ref": "controller"
            }
          }
        },
        "cont": {
          "flow": {
            "flow_id": "seq.effect.discard_card",
            "env": {
              "card": "memory:discard_card"
            }
          }
        }
      }
    }
  ],
  "effects": [
    {
      "and": {
        "left": {
          "flow": {
            "flow_id": "seq.interrupt.cancel",
            "env": {
              "target_kind": "chaos_token",
              "token": {
                "step": "subject"
              }
            }
          }
        },
        "right": {
          "flow": {
            "flow_id": "seq.effect.return_chaos_token",
            "env": {
              "token": {
                "step": "subject"
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.reveal_chaos_token",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// 01505 Wendy Adams — `reaction` + `elder_sign`.
pub const WENDY_ADAMS_01505_ELDER_SIGN_JSON: &str = r#"{
  "ability_id": "elder_sign:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test.st_4_symbol",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "performing_is": "controller"
      },
      {
        "eq": [
          {
            "step": "token_kind"
          },
          {
            "lit": "elder_sign"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
          "cmp": {
            "left": {
              "count": {
                "set": {
                  "matching": {
                    "entity": "card",
                    "zones": [
                      "play"
                    ],
                    "card_code": "01514"
                  }
                }
              }
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.effect.register",
            "env": {
              "bearer": "controller",
              "lifetime": "duration",
              "duration": "this_skill_test",
              "auto_succeed": "true"
            }
          }
        },
        "else": {
          "flow": {
            "flow_id": "seq.effect.register",
            "env": {
              "bearer": "controller",
              "lifetime": "duration",
              "duration": "this_skill_test",
              "stat": "skill_value",
              "op": "add",
              "value": 0
            }
          }
        }
      }
    }
  ]
}"#;

/// 01531 Old Book of Lore — `action` · search.
pub const OLD_BOOK_OF_LORE_01531_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "01531:investigator",
        "kind": "target_entity",
        "bind_key": "picked_investigator",
        "candidates": {
          "filter": {
            "entity": "investigator",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        },
        "cont": {
          "flow": {
            "flow_id": "seq.effect.search",
            "env": {
              "investigator": "memory:picked_investigator",
              "deck": "investigator_deck",
              "top": 3,
              "pick": 1,
              "outcome": "draw",
              "shuffle": "true"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01686 Old Book of Lore↑ — `action` · search · **Then**.
pub const OLD_BOOK_OF_LORE_01686_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "01686:investigator",
        "kind": "target_entity",
        "bind_key": "picked_investigator",
        "candidates": {
          "filter": {
            "entity": "investigator",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        },
        "cont": {
          "then": {
            "before": {
              "flow": {
                "flow_id": "seq.effect.search",
                "env": {
                  "investigator": "memory:picked_investigator",
                  "deck": "investigator_deck",
                  "top": 3,
                  "pick": 1,
                  "outcome": "draw",
                  "bind_picked": "searched_card",
                  "shuffle": "true"
                }
              }
            },
            "then": {
              "ask": {
                "ask_id": "01686:play_may",
                "kind": "choose_branch",
                "bind_key": "play_choice",
                "candidates": {
                  "options": [
                    "spend_and_play",
                    "skip"
                  ]
                },
                "cont": {
                  "if": {
                    "pred": {
                      "eq": [
                        {
                          "memory": {
                            "key": "play_choice"
                          }
                        },
                        {
                          "lit": "spend_and_play"
                        }
                      ]
                    },
                    "then": {
                      "then": {
                        "before": {
                          "flow": {
                            "flow_id": "seq.effect.spend_token",
                            "env": {
                              "token": "secret",
                              "amount": 1,
                              "card": {
                                "ref": "source"
                              }
                            }
                          }
                        },
                        "then": {
                          "flow": {
                            "flow_id": "seq.effect.play_card",
                            "env": {
                              "investigator": "memory:picked_investigator",
                              "card": "memory:searched_card",
                              "cost_delta": -2
                            }
                          }
                        }
                      }
                    },
                    "else": {
                      "pass": null
                    }
                  }
                }
              }
            }
          }
        }
      }
    }
  ]
}"#;

/// 01532 Research Librarian — `reaction` · search.
pub const RESEARCH_LIBRARIAN_01532_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.zone.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.search",
        "env": {
          "investigator": "controller",
          "deck": "investigator_deck",
          "card_type": "asset",
          "trait": "Tome",
          "pick": 1,
          "outcome": "add_to_hand",
          "shuffle": "true"
        }
      }
    }
  ]
}"#;

/// 01561 Scrying — `action` · look_at.
pub const SCRYING_01561_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.spend_token",
        "env": {
          "token": "charge",
          "amount": 1,
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.look_at",
        "env": {
          "investigator": "controller",
          "deck_scope": "any_investigator_or_encounter",
          "top": 3,
          "reorder": "true"
        }
      }
    }
  ]
}"#;

/// 01690 Scrying↑ — `free` · look_at.
pub const SCRYING_01690_FREE_JSON: &str = r#"{
  "ability_id": "free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.spend_token",
        "env": {
          "token": "charge",
          "amount": 1,
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.look_at",
        "env": {
          "investigator": "controller",
          "deck_scope": "any_investigator_or_encounter",
          "top": 3,
          "reorder": "true",
          "bind_key": "looked_cards"
        }
      }
    },
    {
      "if": {
        "pred": {
          "any": [
            {
              "includes": [
                {
                  "proj": {
                    "of": {
                      "memory": {
                        "key": "looked_cards"
                      }
                    },
                    "field": "traits"
                  }
                },
                {
                  "lit": "Terror"
                }
              ]
            },
            {
              "includes": [
                {
                  "proj": {
                    "of": {
                      "memory": {
                        "key": "looked_cards"
                      }
                    },
                    "field": "traits"
                  }
                },
                {
                  "lit": "Omen"
                }
              ]
            }
          ]
        },
        "then": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "horror",
              "amount": 1,
              "target": "controller"
            }
          }
        },
        "else": "empty"
      }
    }
  ]
}"#;

/// 01563 Arcane Initiate — `forced` + `free` · search.
pub const ARCANE_INITIATE_01563_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.zone.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.place_doom",
        "env": {
          "amount": 1,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01563 Arcane Initiate — `forced` + `free` · search.
pub const ARCANE_INITIATE_01563_FREE_JSON: &str = r#"{
  "ability_id": "free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.search",
        "env": {
          "investigator": "controller",
          "deck": "investigator_deck",
          "top": 3,
          "trait": "Spell",
          "pick": 1,
          "outcome": "draw",
          "shuffle": "true"
        }
      }
    }
  ]
}"#;

/// 01570 Book of Shadows — `action`.
pub const BOOK_OF_SHADOWS_01570_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "01570:spell",
        "kind": "target_entity",
        "bind_key": "picked_spell",
        "candidates": {
          "filter": {
            "entity": "card",
            "card_types": [
              "asset"
            ],
            "traits": [
              "Spell"
            ],
            "owned_by": {
              "ref": "controller"
            }
          }
        },
        "cont": {
          "flow": {
            "flow_id": "seq.effect.place_token",
            "env": {
              "token": "charge",
              "amount": 1,
              "target": "memory:picked_spell"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01127 Southside — `action` · search.
pub const SOUTHSIDE_01127_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": {
    "once_per": "game"
  },
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.search",
        "env": {
          "investigator": "triggerer",
          "deck": "investigator_deck",
          "card_type": "asset",
          "trait": "Ally",
          "pick": 1,
          "outcome": "add_to_hand",
          "shuffle": "true"
        }
      }
    }
  ]
}"#;

/// 01129 Miskatonic University — `action` · search.
pub const MISKATONIC_UNIVERSITY_01129_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": {
    "once_per": "game"
  },
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.search",
        "env": {
          "investigator": "triggerer",
          "deck": "investigator_deck",
          "top": 6,
          "trait_any": "Tome,Spell",
          "pick": 1,
          "outcome": "add_to_hand",
          "shuffle": "true"
        }
      }
    }
  ]
}"#;


/// === Revised Core R11 — remaining player assets, events, weaknesses (31 IR + 01508 grant) ===

/// 01506 Roland's .38 Special — `action` · Fight.
pub const ROLANDS_38_SPECIAL_01506_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "action_type": "fight",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_token",
        "env": {
          "token": "ammo",
          "amount": 1,
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "01506:implicit_attack",
        "kind": "target_entity",
        "bind_key": "picked_enemy",
        "candidates": {
          "filter": {
            "entity": "enemy",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        },
        "cont": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "combat",
              "test_kind": "attack",
              "investigator": "controller",
              "enemy": "memory:picked_enemy"
            },
            "inserts": [
              {
                "at": "after_st_1_frame",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "cmp": {
                          "left": {
                            "char": {
                              "of": {
                                "location_of": {
                                  "ref": "controller"
                                }
                              },
                              "name": "clues"
                            }
                          },
                          "op": "ge",
                          "right": {
                            "lit": 1
                          }
                        }
                      },
                      "then": {
                        "flow": {
                          "flow_id": "seq.effect.register",
                          "env": {
                            "bearer": "controller",
                            "lifetime": "duration",
                            "duration": "this_skill_test",
                            "stat": "skill_combat",
                            "op": "add",
                            "value": 3
                          }
                        }
                      },
                      "else": {
                        "flow": {
                          "flow_id": "seq.effect.register",
                          "env": {
                            "bearer": "controller",
                            "lifetime": "duration",
                            "duration": "this_skill_test",
                            "stat": "skill_combat",
                            "op": "add",
                            "value": 1
                          }
                        }
                      }
                    }
                  },
                  {
                    "flow": {
                      "flow_id": "seq.effect.register",
                      "env": {
                        "bearer": "controller",
                        "lifetime": "duration",
                        "duration": "this_skill_test",
                        "plan_kind": "attack_damage",
                        "op": "add",
                        "value": 1,
                        "apply_mode": "consume_choose_one_leg"
                      }
                    }
                  }
                ]
              },
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": true
                      },
                      "then": {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "damage",
                            "amount": 1,
                            "investigator": "controller",
                            "enemy": "memory:picked_enemy"
                          }
                        }
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            ]
          }
        }
      }
    }
  ]
}"#;

/// 01507 Cover Up — `revelation` + `reaction` + `forced`.
pub const COVER_UP_01507_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.zone.move",
        "env": {
          "subject": {
            "ref": "source"
          },
          "destination": {
            "threat_area_of": {
              "ref": "controller"
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.place_token",
        "env": {
          "token": "clue",
          "amount": 3,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01507 Cover Up — `revelation` + `reaction` + `forced`.
pub const COVER_UP_01507_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.effect.discover_clue",
    "slot": "simultaneous", "timing_word": "would"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "actor"
          },
          {
            "ref": "controller"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "location"
          },
          {
            "location_of": {
              "ref": "controller"
            }
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.replace.instead",
        "env": {
          "target_kind": "discover_clue",
          "sequence": "current",
          "replacement": "seq.effect.remove_token",
          "token": "clue",
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01507 Cover Up — `revelation` + `reaction` + `forced`.
pub const COVER_UP_01507_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.scenario.resolution",
    "slot": "simultaneous", "timing_word": "when"
  },
  "condition": {
    "cmp": {
      "left": {
        "char": {
          "of": {
            "ref": "source"
          },
          "name": "clues"
        }
      },
      "op": "ge",
      "right": {
        "lit": 1
      }
    }
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.suffer_trauma",
        "env": {
          "kind": "mental",
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// 01509 The Necronomicon — `revelation` + `constant` + `action`.
pub const NECRONOMICON_01509_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.zone.move",
        "env": {
          "subject": {
            "ref": "source"
          },
          "destination": {
            "threat_area_of": {
              "ref": "controller"
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.place_token",
        "env": {
          "token": "horror",
          "amount": 3,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01509 The Necronomicon — `revelation` + `constant` + `action`.
pub const NECRONOMICON_01509_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "while_in_play",
          "treat_token": "elder_sign",
          "as_token": "auto_fail"
        }
      }
    }
  ]
}"#;

/// 01509 The Necronomicon — `revelation` + `constant` + `action`.
/// 01509 The Necronomicon — `constant:1`: cannot leave play while it has 1 or more horror on it.
pub const NECRONOMICON_01509_CONSTANT_1_JSON: &str = r#"{
  "ability_id": "constant:1",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "cmp": {
      "left": {
        "char": {
          "of": {
            "ref": "source"
          },
          "name": "horror"
        }
      },
      "op": "ge",
      "right": {
        "lit": 1
      }
    }
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "ref": "source"
          },
          "lifetime": "while_in_play",
          "forbid_intent": "leave_play"
        }
      }
    }
  ]
}"#;

pub const NECRONOMICON_01509_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "then": {
        "before": {
          "flow": {
            "flow_id": "seq.effect.move_token",
            "env": {
              "token": "horror",
              "amount": 1,
              "from": {
                "ref": "source"
              },
              "to": {
                "ref": "controller"
              }
            }
          }
        },
        "then": {
          "if": {
            "pred": {
              "eq": [
                {
                  "char": {
                    "of": {
                      "ref": "source"
                    },
                    "name": "horror"
                  }
                },
                {
                  "lit": 0
                }
              ]
            },
            "then": {
              "flow": {
                "flow_id": "seq.effect.discard_card",
                "env": {
                  "card": {
                    "ref": "source"
                  }
                }
              }
            },
            "else": "empty"
          }
        }
      }
    }
  ]
}"#;

/// 01510 On the Lam — `play` · Fast.
pub const ON_THE_LAM_01510_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.turn.begin",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "ref": "controller"
      },
      {
        "ref": "active_investigator"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "duration",
          "duration": "end_of_round",
          "forbid_intent": "enemy_attack",
          "exclude_trait": "Elite"
        }
      }
    }
  ]
}"#;

/// 01511 Hospital Debts — `revelation` + `free` + `forced`.
pub const HOSPITAL_DEBTS_01511_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.zone.move",
        "env": {
          "subject": {
            "ref": "source"
          },
          "destination": {
            "threat_area_of": {
              "ref": "controller"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01511 Hospital Debts — `revelation` + `free` + `forced`.
pub const HOSPITAL_DEBTS_01511_FREE_JSON: &str = r#"{
  "ability_id": "free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": {
    "per": "round",
    "n": 2
  },
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.move_token",
        "env": {
          "token": "resource",
          "amount": 1,
          "from": {
            "ref": "controller"
          },
          "to": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01511 Hospital Debts — `revelation` + `free` + `forced`.
pub const HOSPITAL_DEBTS_01511_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.scenario.resolution",
    "slot": "simultaneous", "timing_word": "when"
  },
  "condition": {
    "cmp": {
      "left": {
        "char": {
          "of": {
            "ref": "source"
          },
          "name": "resources"
        }
      },
      "op": "lt",
      "right": {
        "lit": 6
      }
    }
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.modify_xp",
        "env": {
          "amount": -2,
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// 01512 Heirloom of Hyperborea — `reaction`.
pub const HEIRLOOM_OF_HYPERBOREA_01512_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.play_card",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "actor"
          },
          {
            "ref": "controller"
          }
        ]
      },
      {
        "includes": [
          {
            "proj": {
              "of": {
                "step": "subject"
              },
              "field": "traits"
            }
          },
          {
            "lit": "Spell"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw.investigator",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// 01514 Wendy's Amulet — `constant` + `forced`.
pub const WENDYS_AMULET_01514_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "while_in_play",
          "grant_play_from": "top_discard_event"
        }
      }
    }
  ]
}"#;

/// 01514 Wendy's Amulet — `constant` + `forced`.
pub const WENDYS_AMULET_01514_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.discard_card",
    "slot": "simultaneous", "timing_word": "would"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "controller_of": {
              "step": "subject"
            }
          },
          {
            "ref": "controller"
          }
        ]
      },
      {
        "eq": [
          {
            "proj": {
              "of": {
                "step": "subject"
              },
              "field": "card_type"
            }
          },
          {
            "lit": "event"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.replace.instead",
        "env": {
          "target_kind": "discard_card",
          "sequence": "current",
          "replacement": "seq.zone.move",
          "subject": {
            "step": "subject"
          },
          "destination": "deck_bottom"
        }
      }
    }
  ]
}"#;

/// 01515 Abandoned and Alone — `revelation` · **And**.
pub const ABANDONED_AND_ALONE_01515_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "and": {
        "left": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "horror",
              "amount": 2,
              "direct": "true",
              "target": "controller"
            }
          }
        },
        "right": {
          "flow": {
            "flow_id": "seq.effect.remove_from_game",
            "env": {
              "zone": "discard",
              "investigator": "controller"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01520 Machete — `action` · Fight.
pub const MACHETE_01520_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "action_type": "fight",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "01520:implicit_attack",
        "kind": "target_entity",
        "bind_key": "picked_enemy",
        "candidates": {
          "filter": {
            "entity": "enemy",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        },
        "cont": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "combat",
              "test_kind": "attack",
              "investigator": "controller",
              "enemy": "memory:picked_enemy"
            },
            "inserts": [
              {
                "at": "after_st_1_frame",
                "body": [
                  {
                    "flow": {
                      "flow_id": "seq.effect.register",
                      "env": {
                        "bearer": "controller",
                        "lifetime": "duration",
                        "duration": "this_skill_test",
                        "stat": "skill_combat",
                        "op": "add",
                        "value": 1
                      }
                    }
                  },
                  {
                    "if": {
                      "pred": {
                        "all": [
                          {
                            "cmp": {
                              "left": {
                                "count": {
                                  "set": {
                                    "matching": {
                                      "entity": "enemy",
                                      "engaged_with": {
                                        "ref": "controller"
                                      }
                                    }
                                  }
                                }
                              },
                              "op": "eq",
                              "right": {
                                "lit": 1
                              }
                            }
                          },
                          {
                            "cmp": {
                              "left": {
                                "count": {
                                  "set": {
                                    "matching": {
                                      "entity": "enemy",
                                      "engaged_with": {
                                        "ref": "controller"
                                      },
                                      "other_than": {
                                        "memory": {
                                          "key": "picked_enemy"
                                        }
                                      }
                                    }
                                  }
                                }
                              },
                              "op": "eq",
                              "right": {
                                "lit": 0
                              }
                            }
                          }
                        ]
                      },
                      "then": {
                        "flow": {
                          "flow_id": "seq.effect.register",
                          "env": {
                            "bearer": "controller",
                            "lifetime": "duration",
                            "duration": "this_skill_test",
                            "plan_kind": "attack_damage",
                            "op": "add",
                            "value": 1,
                            "apply_mode": "consume_choose_one_leg"
                          }
                        }
                      },
                      "else": "empty"
                    }
                  }
                ]
              },
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": true
                      },
                      "then": {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "damage",
                            "amount": 1,
                            "investigator": "controller",
                            "enemy": "memory:picked_enemy"
                          }
                        }
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            ]
          }
        }
      }
    }
  ]
}"#;

/// 01529 Shotgun — `action` · Fight.
pub const SHOTGUN_01529_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "action_type": "fight",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_token",
        "env": {
          "token": "ammo",
          "amount": 1,
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "01529:implicit_attack",
        "kind": "target_entity",
        "bind_key": "picked_enemy",
        "candidates": {
          "filter": {
            "entity": "enemy",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        },
        "cont": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "combat",
              "test_kind": "attack",
              "investigator": "controller",
              "enemy": "memory:picked_enemy"
            },
            "inserts": [
              {
                "at": "after_st_1_frame",
                "body": [
                  {
                    "flow": {
                      "flow_id": "seq.effect.register",
                      "env": {
                        "bearer": "controller",
                        "lifetime": "duration",
                        "duration": "this_skill_test",
                        "stat": "skill_combat",
                        "op": "add",
                        "value": 3
                      }
                    }
                  }
                ]
              },
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": true
                      },
                      "then": {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "damage",
                            "amount": {
                              "step": "succeed_by"
                            },
                            "min": 1,
                            "max": 5,
                            "investigator": "controller",
                            "enemy": "memory:picked_enemy"
                          }
                        }
                      },
                      "else": {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "damage",
                            "amount": {
                              "step": "fail_by"
                            },
                            "min": 1,
                            "max": 5,
                            "investigator": "controller",
                            "redirect_friendly_fire": "true"
                          }
                        }
                      }
                    }
                  }
                ]
              }
            ]
          }
        }
      }
    }
  ]
}"#;

/// 01536 Mind over Matter — `play` · Fast.
pub const MIND_OVER_MATTER_01536_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_window",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "ref": "controller"
      },
      {
        "ref": "active_investigator"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "duration",
          "duration": "end_of_round",
          "substitute_skill": "intellect",
          "for_skills": "combat,agility"
        }
      }
    }
  ]
}"#;

/// 01538 Barricade — `play` + `constant` + `forced`.
pub const BARRICADE_01538_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.attach",
        "env": {
          "card": {
            "ref": "source"
          },
          "target": {
            "location_of": {
              "ref": "controller"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01538 Barricade — `play` + `constant` + `forced`.
pub const BARRICADE_01538_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "location_of": {
              "ref": "source"
            }
          },
          "lifetime": "while_in_play",
          "forbid_intent": "enemy_move_into",
          "exclude_trait": "Elite"
        }
      }
    }
  ]
}"#;

/// 01538 Barricade — `play` + `constant` + `forced`.
pub const BARRICADE_01538_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.move",
    "slot": "simultaneous", "timing_word": "when"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject_kind"
          },
          {
            "lit": "investigator"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "origin"
          },
          {
            "location_of": {
              "ref": "source"
            }
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01541 Disc of Itzamna — `reaction`.
pub const DISC_OF_ITZAMNA_01541_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.zone.move",
    "slot": "simultaneous", "timing_word": "when"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "step": "subject"
              },
              "field": "card_type"
            }
          },
          {
            "lit": "enemy"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "destination"
          },
          {
            "location_of": {
              "ref": "controller"
            }
          }
        ]
      },
      {
        "not": {
          "includes": [
            {
              "proj": {
                "of": {
                  "step": "subject"
                },
                "field": "traits"
              }
            },
            {
              "lit": "Elite"
            }
          ]
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": {
            "step": "subject"
          }
        }
      }
    }
  ]
}"#;

/// 01542 Encyclopedia — `action`.
pub const ENCYCLOPEDIA_01542_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "01542:investigator",
        "kind": "target_entity",
        "bind_key": "picked_investigator",
        "candidates": {
          "filter": {
            "entity": "investigator",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        },
        "cont": {
          "ask": {
            "ask_id": "01542:skill",
            "kind": "choose_branch",
            "bind_key": "picked_skill",
            "candidates": {
              "options": [
                "skill_willpower",
                "skill_intellect",
                "skill_combat",
                "skill_agility"
              ]
            },
            "cont": {
              "flow": {
                "flow_id": "seq.effect.register",
                "env": {
                  "bearer": "memory:picked_investigator",
                  "lifetime": "duration",
                  "duration": "end_of_phase",
                  "stat": "memory:picked_skill",
                  "op": "add",
                  "value": 2
                }
              }
            }
          }
        }
      }
    }
  ]
}"#;

/// 01548 Leo De Luca — `constant`.
pub const LEO_DE_LUCA_01548_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "while_in_play",
          "stat": "additional_action",
          "op": "add",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 01554 Leo De Luca↑ — `constant`.
pub const LEO_DE_LUCA_01554_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "while_in_play",
          "stat": "additional_action",
          "op": "add",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 01550 Elusive — `play` · Fast · **And**.
pub const ELUSIVE_01550_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_window",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "ref": "controller"
      },
      {
        "ref": "active_investigator"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "and": {
        "left": {
          "flow": {
            "flow_id": "seq.effect.disengage",
            "env": {
              "investigator": "controller",
              "scope": "all_engaged"
            }
          }
        },
        "right": {
          "ask": {
            "ask_id": "01550:location",
            "kind": "target_entity",
            "bind_key": "picked_location",
            "candidates": {
              "filter": {
                "entity": "location",
                "revealed": true,
                "no_enemies": true
              }
            },
            "cont": {
              "flow": {
                "flow_id": "seq.effect.move",
                "env": {
                  "move_kind": "move_to",
                  "subject": "controller",
                  "destination": "memory:picked_location"
                }
              }
            }
          }
        }
      }
    }
  ]
}"#;

/// 01555 Cat Burglar — `constant` + `action`.
pub const CAT_BURGLAR_01555_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "while_in_play",
          "stat": "skill_agility",
          "op": "add",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 01555 Cat Burglar — `constant` + `action`.
pub const CAT_BURGLAR_01555_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "duration",
          "duration": "this_action",
          "restriction": "skip_aoo"
        }
      }
    },
    {
      "and": {
        "left": {
          "flow": {
            "flow_id": "seq.effect.disengage",
            "env": {
              "investigator": "controller",
              "scope": "all_engaged"
            }
          }
        },
        "right": {
          "ask": {
            "ask_id": "01555:location",
            "kind": "target_entity",
            "bind_key": "picked_location",
            "candidates": {
              "filter": {
                "entity": "location",
                "at": {
                  "connecting_to": {
                    "location_of": {
                      "ref": "controller"
                    }
                  }
                }
              }
            },
            "cont": {
              "flow": {
                "flow_id": "seq.effect.move",
                "env": {
                  "move_kind": "move",
                  "subject": "controller",
                  "destination": "memory:picked_location"
                }
              }
            }
          }
        }
      }
    }
  ]
}"#;

/// 01556 Sure Gamble — `play` · Fast.
pub const SURE_GAMBLE_01556_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.skill_test.st_3_reveal",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "performing_is": "controller"
      },
      {
        "cmp": {
          "left": {
            "step": "token_modifier"
          },
          "op": "lt",
          "right": {
            "lit": 0
          }
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.modify_chaos_token",
        "env": {
          "token": {
            "step": "subject"
          },
          "op": "negate_negative_to_positive"
        }
      }
    }
  ]
}"#;

/// 01560 Shrivelling — `action` · Fight.
pub const SHRIVELLING_01560_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "action_type": "fight",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_token",
        "env": {
          "token": "charge",
          "amount": 1,
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "01560:implicit_attack",
        "kind": "target_entity",
        "bind_key": "picked_enemy",
        "candidates": {
          "filter": {
            "entity": "enemy",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        },
        "cont": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "willpower",
              "test_kind": "attack",
              "investigator": "controller",
              "enemy": "memory:picked_enemy"
            },
            "inserts": [
              {
                "at": "after_st_1_frame",
                "body": [
                  {
                    "flow": {
                      "flow_id": "seq.effect.register",
                      "env": {
                        "bearer": "controller",
                        "lifetime": "duration",
                        "duration": "this_skill_test",
                        "plan_kind": "attack_damage",
                        "op": "add",
                        "value": 1,
                        "apply_mode": "consume_choose_one_leg"
                      }
                    }
                  }
                ]
              },
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": true
                      },
                      "then": {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "damage",
                            "amount": 1,
                            "investigator": "controller",
                            "enemy": "memory:picked_enemy"
                          }
                        }
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              },
              {
                "at": "before_st_8",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "any": [
                          {
                            "includes": [
                              {
                                "step": "revealed_symbols"
                              },
                              {
                                "lit": "skull"
                              }
                            ]
                          },
                          {
                            "includes": [
                              {
                                "step": "revealed_symbols"
                              },
                              {
                                "lit": "cultist"
                              }
                            ]
                          },
                          {
                            "includes": [
                              {
                                "step": "revealed_symbols"
                              },
                              {
                                "lit": "tablet"
                              }
                            ]
                          },
                          {
                            "includes": [
                              {
                                "step": "revealed_symbols"
                              },
                              {
                                "lit": "elder_thing"
                              }
                            ]
                          },
                          {
                            "includes": [
                              {
                                "step": "revealed_symbols"
                              },
                              {
                                "lit": "auto_fail"
                              }
                            ]
                          }
                        ]
                      },
                      "then": {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "horror",
                            "amount": 1,
                            "target": "controller"
                          }
                        }
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            ]
          }
        }
      }
    }
  ]
}"#;

/// 01566 Blinding Light — `play` · Evade.
pub const BLINDING_LIGHT_01566_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "action_type": "evade",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "01566:implicit_evade",
        "kind": "target_entity",
        "bind_key": "picked_enemy",
        "candidates": {
          "filter": {
            "entity": "enemy",
            "engaged_with": {
              "ref": "controller"
            }
          }
        },
        "cont": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "willpower",
              "test_kind": "evasion_attempt",
              "investigator": "controller",
              "enemy": "memory:picked_enemy"
            },
            "inserts": [
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": true
                      },
                      "then": {
                        "seq": [
                          {
                            "flow": {
                              "flow_id": "seq.effect.evade",
                              "env": {
                                "enemy": "memory:picked_enemy",
                                "investigator": "controller"
                              }
                            }
                          },
                          {
                            "flow": {
                              "flow_id": "seq.effect.deal",
                              "env": {
                                "kind": "damage",
                                "amount": 1,
                                "target": "memory:picked_enemy"
                              }
                            }
                          }
                        ]
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              },
              {
                "at": "before_st_8",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "any": [
                          {
                            "includes": [
                              {
                                "step": "revealed_symbols"
                              },
                              {
                                "lit": "skull"
                              }
                            ]
                          },
                          {
                            "includes": [
                              {
                                "step": "revealed_symbols"
                              },
                              {
                                "lit": "cultist"
                              }
                            ]
                          },
                          {
                            "includes": [
                              {
                                "step": "revealed_symbols"
                              },
                              {
                                "lit": "tablet"
                              }
                            ]
                          },
                          {
                            "includes": [
                              {
                                "step": "revealed_symbols"
                              },
                              {
                                "lit": "elder_thing"
                              }
                            ]
                          },
                          {
                            "includes": [
                              {
                                "step": "revealed_symbols"
                              },
                              {
                                "lit": "auto_fail"
                              }
                            ]
                          }
                        ]
                      },
                      "then": {
                        "flow": {
                          "flow_id": "seq.effect.lose_action",
                          "env": {
                            "amount": 1,
                            "investigator": "controller"
                          }
                        }
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            ]
          }
        }
      }
    }
  ]
}"#;

/// 01569 Blinding Light↑ — `play` · Evade.
pub const BLINDING_LIGHT_01569_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "action_type": "evade",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "01569:implicit_evade",
        "kind": "target_entity",
        "bind_key": "picked_enemy",
        "candidates": {
          "filter": {
            "entity": "enemy",
            "engaged_with": {
              "ref": "controller"
            }
          }
        },
        "cont": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "willpower",
              "test_kind": "evasion_attempt",
              "investigator": "controller",
              "enemy": "memory:picked_enemy"
            },
            "inserts": [
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": true
                      },
                      "then": {
                        "seq": [
                          {
                            "flow": {
                              "flow_id": "seq.effect.evade",
                              "env": {
                                "enemy": "memory:picked_enemy",
                                "investigator": "controller"
                              }
                            }
                          },
                          {
                            "flow": {
                              "flow_id": "seq.effect.deal",
                              "env": {
                                "kind": "damage",
                                "amount": 2,
                                "target": "memory:picked_enemy"
                              }
                            }
                          }
                        ]
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              },
              {
                "at": "before_st_8",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "any": [
                          {
                            "includes": [
                              {
                                "step": "revealed_symbols"
                              },
                              {
                                "lit": "skull"
                              }
                            ]
                          },
                          {
                            "includes": [
                              {
                                "step": "revealed_symbols"
                              },
                              {
                                "lit": "cultist"
                              }
                            ]
                          },
                          {
                            "includes": [
                              {
                                "step": "revealed_symbols"
                              },
                              {
                                "lit": "tablet"
                              }
                            ]
                          },
                          {
                            "includes": [
                              {
                                "step": "revealed_symbols"
                              },
                              {
                                "lit": "elder_thing"
                              }
                            ]
                          },
                          {
                            "includes": [
                              {
                                "step": "revealed_symbols"
                              },
                              {
                                "lit": "auto_fail"
                              }
                            ]
                          }
                        ]
                      },
                      "then": {
                        "and": {
                          "left": {
                            "flow": {
                              "flow_id": "seq.effect.lose_action",
                              "env": {
                                "amount": 1,
                                "investigator": "controller"
                              }
                            }
                          },
                          "right": {
                            "flow": {
                              "flow_id": "seq.effect.deal",
                              "env": {
                                "kind": "horror",
                                "amount": 1,
                                "target": "controller"
                              }
                            }
                          }
                        }
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            ]
          }
        }
      }
    }
  ]
}"#;

/// 01568 Mind Wipe — `play` · Fast.
pub const MIND_WIPE_01568_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.framework.phase_boundary",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "step": "boundary"
      },
      {
        "lit": "begins"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "01568:enemy",
        "kind": "target_entity",
        "bind_key": "picked_enemy",
        "candidates": {
          "filter": {
            "entity": "enemy",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            },
            "traits": {
              "none": [
                "Elite"
              ]
            }
          }
        },
        "cont": {
          "flow": {
            "flow_id": "seq.effect.register",
            "env": {
              "bearer": "memory:picked_enemy",
              "lifetime": "duration",
              "duration": "end_of_phase",
              "blank_text_box": "true"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01571 Grotesque Statue — `reaction` · ST.3 WOULD.
pub const GROTESQUE_STATUE_01571_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.skill_test.st_3_reveal",
    "slot": "simultaneous", "timing_word": "would"
  },
  "condition": {
    "performing_is": "controller"
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_token",
        "env": {
          "token": "charge",
          "amount": 1,
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.replace.instead",
        "env": {
          "target_kind": "reveal_chaos_token",
          "sequence": "current",
          "replacement": "seq.effect.reveal_chaos_token",
          "amount": 2,
          "pick_resolve": 1,
          "ignore_rest": "true"
        }
      }
    }
  ]
}"#;

/// 01574 Baseball Bat — `action` · Fight.
pub const BASEBALL_BAT_01574_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "action_type": "fight",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "01574:implicit_attack",
        "kind": "target_entity",
        "bind_key": "picked_enemy",
        "candidates": {
          "filter": {
            "entity": "enemy",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        },
        "cont": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "combat",
              "test_kind": "attack",
              "investigator": "controller",
              "enemy": "memory:picked_enemy"
            },
            "inserts": [
              {
                "at": "after_st_1_frame",
                "body": [
                  {
                    "flow": {
                      "flow_id": "seq.effect.register",
                      "env": {
                        "bearer": "controller",
                        "lifetime": "duration",
                        "duration": "this_skill_test",
                        "stat": "skill_combat",
                        "op": "add",
                        "value": 2
                      }
                    }
                  },
                  {
                    "flow": {
                      "flow_id": "seq.effect.register",
                      "env": {
                        "bearer": "controller",
                        "lifetime": "duration",
                        "duration": "this_skill_test",
                        "plan_kind": "attack_damage",
                        "op": "add",
                        "value": 1,
                        "apply_mode": "consume_choose_one_leg"
                      }
                    }
                  }
                ]
              },
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": true
                      },
                      "then": {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "damage",
                            "amount": 1,
                            "investigator": "controller",
                            "enemy": "memory:picked_enemy"
                          }
                        }
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              },
              {
                "at": "before_st_8",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "any": [
                          {
                            "includes": [
                              {
                                "step": "revealed_symbols"
                              },
                              {
                                "lit": "skull"
                              }
                            ]
                          },
                          {
                            "includes": [
                              {
                                "step": "revealed_symbols"
                              },
                              {
                                "lit": "auto_fail"
                              }
                            ]
                          }
                        ]
                      },
                      "then": {
                        "flow": {
                          "flow_id": "seq.effect.discard_card",
                          "env": {
                            "card": {
                              "ref": "source"
                            }
                          }
                        }
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            ]
          }
        }
      }
    }
  ]
}"#;

/// 01585 Will to Survive — `play` · Fast.
pub const WILL_TO_SURVIVE_01585_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_window",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "ref": "controller"
      },
      {
        "ref": "active_investigator"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "duration",
          "duration": "end_of_turn",
          "forbid_intent": "reveal_chaos_token"
        }
      }
    }
  ]
}"#;

/// 01596 Amnesia — `revelation`.
pub const AMNESIA_01596_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "investigator": "controller",
          "zone": "hand",
          "keep": 1
        }
      }
    }
  ]
}"#;

/// 01598 Haunted — `revelation` + `constant` + `action`.
pub const HAUNTED_01598_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.zone.move",
        "env": {
          "subject": {
            "ref": "source"
          },
          "destination": {
            "threat_area_of": {
              "ref": "controller"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01598 Haunted — `revelation` + `constant` + `action`.
pub const HAUNTED_01598_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "while_in_play",
          "stat": "all_skills",
          "op": "sub",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 01598 Haunted — `revelation` + `constant` + `action`.
pub const HAUNTED_01598_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01599 Psychosis — `revelation` + `forced` + `action`.
pub const PSYCHOSIS_01599_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.zone.move",
        "env": {
          "subject": {
            "ref": "source"
          },
          "destination": {
            "threat_area_of": {
              "ref": "controller"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01599 Psychosis — `revelation` + `forced` + `action`.
pub const PSYCHOSIS_01599_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.deal",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "includes": [
          {
            "step": "subjects"
          },
          {
            "ref": "controller"
          }
        ]
      },
      {
        "cmp": {
          "left": {
            "step": "horror"
          },
          "op": "gt",
          "right": {
            "lit": 0
          }
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "damage",
          "amount": 1,
          "direct": "true",
          "target": "controller"
        }
      }
    }
  ]
}"#;

/// 01599 Psychosis — `revelation` + `forced` + `action`.
pub const PSYCHOSIS_01599_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01600 Hypochondria — `revelation` + `forced` + `action`.
pub const HYPOCHONDRIA_01600_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.zone.move",
        "env": {
          "subject": {
            "ref": "source"
          },
          "destination": {
            "threat_area_of": {
              "ref": "controller"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01600 Hypochondria — `revelation` + `forced` + `action`.
pub const HYPOCHONDRIA_01600_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.deal",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "includes": [
          {
            "step": "subjects"
          },
          {
            "ref": "controller"
          }
        ]
      },
      {
        "cmp": {
          "left": {
            "step": "damage"
          },
          "op": "gt",
          "right": {
            "lit": 0
          }
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "horror",
          "amount": 1,
          "direct": "true",
          "target": "controller"
        }
      }
    }
  ]
}"#;

/// 01600 Hypochondria — `revelation` + `forced` + `action`.
pub const HYPOCHONDRIA_01600_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01603 Stubborn Detective — `constant`.
pub const STUBBORN_DETECTIVE_01603_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "location_of": {
          "ref": "source"
        }
      },
      {
        "location_of": {
          "ref": "controller"
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "while_in_play",
          "blank_text_box": "true"
        }
      }
    }
  ]
}"#;


/// === Revised Core R12 — remaining NotZ encounter cards (38 IR + 3 scenario grants -> 100% Revised Core!) ===

/// 01117 Lita Chantler — `constant` + `reaction` · story asset.
pub const LITA_CHANTLER_01117_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "each_in": {
              "matching": {
                "entity": "investigator",
                "at": {
                  "location_of": {
                    "ref": "source"
                  }
                }
              }
            }
          },
          "lifetime": "while_in_play",
          "stat": "skill_combat",
          "op": "add",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 01117 Lita Chantler — `constant` + `reaction` · story asset.
pub const LITA_CHANTLER_01117_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.skill_test.st_6_determine",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "success": true
      },
      {
        "test_kind": "attack"
      },
      {
        "eq": [
          {
            "location_of": {
              "ref": "performing"
            }
          },
          {
            "location_of": {
              "ref": "source"
            }
          }
        ]
      },
      {
        "includes": [
          {
            "proj": {
              "of": {
                "step": "target"
              },
              "field": "traits"
            }
          },
          {
            "lit": "Monster"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "performing",
          "lifetime": "duration",
          "duration": "this_skill_test",
          "plan_kind": "attack_damage",
          "op": "add",
          "value": 1,
          "apply_mode": "consume_choose_one_leg"
        }
      }
    }
  ]
}"#;

/// 01117 Lita Chantler — Parley while not controlled by a player (printed on Parlor).
///
/// Cond = `not controlled_by_player(source)`；成功 → `take_control` 源卡。
pub const LITA_CHANTLER_01117_PARLEY_JSON: &str = r#"{
  "ability_id": "action:parley",
  "ability_kind": "action",
  "action_type": "parley",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "not": {
      "controlled_by_player": {
        "ref": "source"
      }
    }
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "intellect",
          "difficulty": 4,
          "test_kind": "parley"
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.take_control",
                      "env": {
                        "card": {
                          "ref": "source"
                        },
                        "controller": "controller"
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

/// 01132 Easttown — `constant`.
pub const EASTTOWN_01132_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "each_in": {
              "matching": {
                "entity": "investigator",
                "at": {
                  "ref": "source"
                }
              }
            }
          },
          "lifetime": "while_in_play",
          "play_cost_delta": -2,
          "card_type": "asset",
          "trait": "Ally"
        }
      }
    }
  ]
}"#;

/// 01152 Arkham Woods — `constant` · willpower.
pub const ARKHAM_WOODS_01152_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "ref": "source"
          },
          "lifetime": "while_in_play",
          "investigation_skill_override": "willpower"
        }
      }
    }
  ]
}"#;

/// 01153 Arkham Woods — `constant` · agility.
pub const ARKHAM_WOODS_01153_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "ref": "source"
          },
          "lifetime": "while_in_play",
          "investigation_skill_override": "agility"
        }
      }
    }
  ]
}"#;

/// 01154 Arkham Woods — `constant` · combat.
pub const ARKHAM_WOODS_01154_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "ref": "source"
          },
          "lifetime": "while_in_play",
          "investigation_skill_override": "combat"
        }
      }
    }
  ]
}"#;

/// 01156 Ritual Site — `forced`.
///
/// *At the end of the round* → `(seq.framework.round_boundary, WHEN)` +
/// `boundary=ends` (distinct from phase_boundary so skipped phases do not lose round timing).
/// Cond: fewer than 2 clues per investigator on this location.
pub const RITUAL_SITE_01156_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.framework.round_boundary",
    "slot": "simultaneous", "timing_word": "when"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "boundary"
          },
          {
            "lit": "ends"
          }
        ]
      },
      {
        "cmp": {
          "left": {
            "char": {
              "of": {
                "ref": "source"
              },
              "name": "clues"
            }
          },
          "op": "lt",
          "right": {
            "mul": [
              {
                "count": {
                  "set": "investigators_in_game"
                }
              },
              {
                "lit": 2
              }
            ]
          }
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.place_clue",
        "env": {
          "to": {
            "ref": "source"
          },
          "fill_to_per_investigator": 2
        }
      }
    }
  ]
}"#;

/// 01158 Umôrdhoth's Wrath — `revelation` · on_fail_by_each.
pub const UMORDHOTHS_WRATH_01158_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "difficulty": 5,
          "investigator": "triggerer"
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "repeat": {
                      "times": {
                        "step": "fail_by"
                      },
                      "body": [
                        {
                          "ask": {
                            "ask_id": "01158:fail_point",
                            "kind": "choose_branch",
                            "bind_key": "wrath_choice",
                            "candidates": {
                              "options": [
                                "discard_hand",
                                "damage_and_horror"
                              ]
                            },
                            "cont": {
                              "if": {
                                "pred": {
                                  "eq": [
                                    {
                                      "memory": {
                                        "key": "wrath_choice"
                                      }
                                    },
                                    {
                                      "lit": "discard_hand"
                                    }
                                  ]
                                },
                                "then": {
                                  "ask": {
                                    "ask_id": "01158:discard_card",
                                    "kind": "target_entity",
                                    "bind_key": "picked_card",
                                    "candidates": {
                                      "filter": {
                                        "entity": "card",
                                        "zones": [
                                          "hand"
                                        ],
                                        "owned_by": {
                                          "ref": "triggerer"
                                        }
                                      }
                                    },
                                    "cont": {
                                      "flow": {
                                        "flow_id": "seq.effect.discard_card",
                                        "env": {
                                          "card": "memory:picked_card"
                                        }
                                      }
                                    }
                                  }
                                },
                                "else": {
                                  "and": {
                                    "left": {
                                      "flow": {
                                        "flow_id": "seq.effect.deal",
                                        "env": {
                                          "kind": "damage",
                                          "amount": 1,
                                          "target": "triggerer"
                                        }
                                      }
                                    },
                                    "right": {
                                      "flow": {
                                        "flow_id": "seq.effect.deal",
                                        "env": {
                                          "kind": "horror",
                                          "amount": 1,
                                          "target": "triggerer"
                                        }
                                      }
                                    }
                                  }
                                }
                              }
                            }
                          }
                        }
                      ]
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

/// 01164 Frozen in Fear — `revelation` + `constant` + `forced`.
pub const FROZEN_IN_FEAR_01164_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.zone.move",
        "env": {
          "subject": {
            "ref": "source"
          },
          "destination": {
            "threat_area_of": {
              "ref": "triggerer"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01164 Frozen in Fear — `revelation` + `constant` + `forced`.
pub const FROZEN_IN_FEAR_01164_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "triggerer",
          "lifetime": "while_in_play",
          "first_action_extra_cost": "move,fight,evade",
          "extra_actions": 1
        }
      }
    }
  ]
}"#;

/// 01164 Frozen in Fear — `revelation` + `constant` + `forced`.
pub const FROZEN_IN_FEAR_01164_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.turn.end",
    "slot": "simultaneous", "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "ref": "triggerer"
      },
      {
        "ref": "active_investigator"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "difficulty": 3,
          "investigator": "triggerer"
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.discard_card",
                      "env": {
                        "card": {
                          "ref": "source"
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

/// 01165 Dissonant Voices — `revelation` + `constant` + `forced`.
pub const DISSONANT_VOICES_01165_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.zone.move",
        "env": {
          "subject": {
            "ref": "source"
          },
          "destination": {
            "threat_area_of": {
              "ref": "triggerer"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01165 Dissonant Voices — `revelation` + `constant` + `forced`.
pub const DISSONANT_VOICES_01165_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "triggerer",
          "lifetime": "while_in_play",
          "forbid_intent": "play_asset_or_event"
        }
      }
    }
  ]
}"#;

/// 01165 Dissonant Voices — `revelation` + `constant` + `forced`.
pub const DISSONANT_VOICES_01165_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.framework.round_boundary",
    "slot": "simultaneous", "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "step": "boundary"
      },
      {
        "lit": "ends"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01167 Crypt Chill — `revelation`.
pub const CRYPT_CHILL_01167_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "difficulty": 4,
          "investigator": "triggerer"
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "if": {
                      "pred": {
                        "cmp": {
                          "left": {
                            "count": {
                              "set": {
                                "matching": {
                                  "entity": "card",
                                  "zones": [
                                    "play"
                                  ],
                                  "card_types": [
                                    "asset"
                                  ],
                                  "owned_by": {
                                    "ref": "triggerer"
                                  }
                                }
                              }
                            }
                          },
                          "op": "ge",
                          "right": {
                            "lit": 1
                          }
                        }
                      },
                      "then": {
                        "ask": {
                          "ask_id": "01167:discard_asset",
                          "kind": "target_entity",
                          "bind_key": "picked_asset",
                          "candidates": {
                            "filter": {
                              "entity": "card",
                              "zones": [
                                "play"
                              ],
                              "card_types": [
                                "asset"
                              ],
                              "owned_by": {
                                "ref": "triggerer"
                              }
                            }
                          },
                          "cont": {
                            "flow": {
                              "flow_id": "seq.effect.discard_card",
                              "env": {
                                "card": "memory:picked_asset"
                              }
                            }
                          }
                        }
                      },
                      "else": {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "damage",
                            "amount": 2,
                            "target": "triggerer"
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

/// 01168 Obscuring Fog — `revelation` + `constant` + `forced`.
pub const OBSCURING_FOG_01168_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.attach",
        "env": {
          "card": {
            "ref": "source"
          },
          "target": {
            "location_of": {
              "ref": "triggerer"
            }
          },
          "limit_per_location": 1
        }
      }
    }
  ]
}"#;

/// 01168 Obscuring Fog — `revelation` + `constant` + `forced`.
pub const OBSCURING_FOG_01168_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "location_of": {
              "ref": "source"
            }
          },
          "lifetime": "while_in_play",
          "stat": "shroud",
          "op": "add",
          "value": 2
        }
      }
    }
  ]
}"#;

/// 01168 Obscuring Fog — `revelation` + `constant` + `forced`.
pub const OBSCURING_FOG_01168_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.skill_test.st_6_determine",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "success": true
      },
      {
        "test_kind": "investigation"
      },
      {
        "eq": [
          {
            "step": "location"
          },
          {
            "location_of": {
              "ref": "source"
            }
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01171 Mysterious Chanting — `revelation`.
pub const MYSTERIOUS_CHANTING_01171_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
          "cmp": {
            "left": {
              "count": {
                "set": {
                  "matching": {
                    "entity": "enemy",
                    "zones": [
                      "play"
                    ],
                    "traits": [
                      "Cultist"
                    ]
                  }
                }
              }
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.effect.place_doom",
            "env": {
              "amount": 2,
              "target_nearest_trait": "Cultist"
            }
          }
        },
        "else": {
          "flow": {
            "flow_id": "seq.effect.search",
            "env": {
              "area": "encounter_deck_and_discard",
              "filter_trait": "Cultist",
              "take_count": 1,
              "then_draw": "true",
              "shuffle": "encounter_deck"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01173 On Wings of Darkness — `revelation` · **Then** + **And**.
pub const ON_WINGS_OF_DARKNESS_01173_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "agility",
          "difficulty": 4,
          "investigator": "triggerer"
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "then": {
                      "before": {
                        "and": {
                          "left": {
                            "flow": {
                              "flow_id": "seq.effect.deal",
                              "env": {
                                "kind": "damage",
                                "amount": 1,
                                "target": "triggerer"
                              }
                            }
                          },
                          "right": {
                            "flow": {
                              "flow_id": "seq.effect.deal",
                              "env": {
                                "kind": "horror",
                                "amount": 1,
                                "target": "triggerer"
                              }
                            }
                          }
                        }
                      },
                      "then": {
                        "and": {
                          "left": {
                            "flow": {
                              "flow_id": "seq.effect.disengage",
                              "env": {
                                "investigator": "triggerer",
                                "exclude_trait": "Nightgaunt"
                              }
                            }
                          },
                          "right": {
                            "ask": {
                              "ask_id": "01173:central_loc",
                              "kind": "target_entity",
                              "bind_key": "picked_location",
                              "candidates": {
                                "filter": {
                                  "entity": "location",
                                  "traits": [
                                    "Central"
                                  ]
                                }
                              },
                              "cont": {
                                "flow": {
                                  "flow_id": "seq.effect.move",
                                  "env": {
                                    "move_kind": "move_to",
                                    "subject": "triggerer",
                                    "destination": "memory:picked_location"
                                  }
                                }
                              }
                            }
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

/// 01174 Locked Door — `revelation` + `constant` + `action`.
pub const LOCKED_DOOR_01174_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.attach",
        "env": {
          "card": {
            "ref": "source"
          },
          "target_most_clues_without": "01174"
        }
      }
    }
  ]
}"#;

/// 01174 Locked Door — `revelation` + `constant` + `action`.
pub const LOCKED_DOOR_01174_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "location_of": {
              "ref": "source"
            }
          },
          "lifetime": "while_in_play",
          "forbid_intent": "investigate"
        }
      }
    }
  ]
}"#;

/// 01174 Locked Door — `revelation` + `constant` + `action`.
pub const LOCKED_DOOR_01174_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "01174:skill_choice",
        "kind": "choose_branch",
        "bind_key": "door_skill",
        "candidates": {
          "options": [
            "combat",
            "agility"
          ]
        },
        "cont": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "memory:door_skill",
              "difficulty": 4,
              "investigator": "triggerer"
            },
            "inserts": [
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": true
                      },
                      "then": {
                        "flow": {
                          "flow_id": "seq.effect.discard_card",
                          "env": {
                            "card": {
                              "ref": "source"
                            }
                          }
                        }
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            ]
          }
        }
      }
    }
  ]
}"#;

/// 01176 The Yellow Sign — `revelation` · **And**.
pub const THE_YELLOW_SIGN_01176_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "difficulty": 4,
          "investigator": "triggerer"
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "and": {
                      "left": {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "horror",
                            "amount": 2,
                            "target": "triggerer"
                          }
                        }
                      },
                      "right": {
                        "flow": {
                          "flow_id": "seq.effect.search",
                          "env": {
                            "investigator": "triggerer",
                            "deck": "investigator_deck",
                            "trait": "Madness",
                            "weakness": "true",
                            "pick": 1,
                            "outcome": "draw",
                            "shuffle": "true"
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

/// 01178 Offer of Power — `revelation` · **And** + **Then**.
pub const OFFER_OF_POWER_01178_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "01178:choice",
        "kind": "choose_branch",
        "bind_key": "power_choice",
        "candidates": {
          "options": [
            "draw_and_doom",
            "take_horror"
          ]
        },
        "cont": {
          "if": {
            "pred": {
              "eq": [
                {
                  "memory": {
                    "key": "power_choice"
                  }
                },
                {
                  "lit": "draw_and_doom"
                }
              ]
            },
            "then": {
              "and": {
                "left": {
                  "flow": {
                    "flow_id": "seq.draw.investigator",
                    "env": {
                      "amount": 2,
                      "investigator": "triggerer"
                    }
                  }
                },
                "right": {
                  "then": {
                    "before": {
                      "flow": {
                        "flow_id": "seq.effect.place_doom",
                        "env": {
                          "amount": 2,
                          "target": "current_agenda"
                        }
                      }
                    },
                    "then": {
                      "flow": {
                        "flow_id": "seq.agenda.advance",
                        "env": {}
                      }
                    }
                  }
                }
              }
            },
            "else": {
              "flow": {
                "flow_id": "seq.effect.deal",
                "env": {
                  "kind": "horror",
                  "amount": 2,
                  "target": "triggerer"
                }
              }
            }
          }
        }
      }
    }
  ]
}"#;

/// 01182 Dreams of R'lyeh — `revelation` + `constant` + `action`.
pub const DREAMS_OF_RLYEH_01182_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.zone.move",
        "env": {
          "subject": {
            "ref": "source"
          },
          "destination": {
            "threat_area_of": {
              "ref": "triggerer"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01182 Dreams of R'lyeh — `revelation` + `constant` + `action`.
pub const DREAMS_OF_RLYEH_01182_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "triggerer",
          "lifetime": "while_in_play",
          "stat": "skill_willpower",
          "op": "sub",
          "value": 1
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "triggerer",
          "lifetime": "while_in_play",
          "stat": "sanity",
          "op": "sub",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 01182 Dreams of R'lyeh — `revelation` + `constant` + `action`.
pub const DREAMS_OF_RLYEH_01182_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "difficulty": 3,
          "investigator": "triggerer"
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.discard_card",
                      "env": {
                        "card": {
                          "ref": "source"
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

/// 01121b The Masked Hunter — `constant`.
pub const THE_MASKED_HUNTER_01121B_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "ref": "source"
          },
          "lifetime": "while_in_play",
          "forbid_engaged_intent": "discover_or_spend_clues"
        }
      }
    }
  ]
}"#;

/// 01138 Herman Collins — `action` · Parley.
pub const HERMAN_COLLINS_01138_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "action_type": "parley",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "investigator": "triggerer",
          "zone": "hand",
          "amount": 4
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.zone.move",
        "env": {
          "subject": {
            "ref": "source"
          },
          "destination": "victory_display"
        }
      }
    }
  ]
}"#;

/// 01157 Umôrdhoth — `forced` + `action`.
pub const UMORDHOTH_01157_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.turn.end",
    "slot": "simultaneous", "timing_word": "when"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.ready",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01157 Umôrdhoth — `forced` + `action`.
pub const UMORDHOTH_01157_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "cmp": {
      "left": {
        "count": {
          "set": {
            "matching": {
              "entity": "card",
              "zones": [
                "play"
              ],
              "owned_by": {
                "ref": "triggerer"
              },
              "card_code": "01117"
            }
          }
        }
      },
      "op": "ge",
      "right": {
        "lit": 1
      }
    }
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.scenario.resolution",
        "env": {
          "resolution": "R3"
        }
      }
    }
  ]
}"#;

/// 01170 Wizard of the Order — `forced`.
pub const WIZARD_OF_THE_ORDER_01170_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.framework.phase_boundary",
    "slot": "simultaneous", "timing_word": "when"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "phase"
          },
          {
            "lit": "mythos"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "boundary"
          },
          {
            "lit": "ends"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.place_doom",
        "env": {
          "amount": 1,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01172 Hunting Nightgaunt — `constant`.
pub const HUNTING_NIGHTGAUNT_01172_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "test_kind": "evasion_attempt"
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "ref": "source"
          },
          "lifetime": "while_in_play",
          "double_negative_chaos_modifiers": "true"
        }
      }
    }
  ]
}"#;

/// 01175 Screeching Byakhee — `constant`.
pub const SCREECHING_BYAKHEE_01175_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "cmp": {
      "left": {
        "count": {
          "set": {
            "matching": {
              "entity": "investigator",
              "engaged_with": {
                "ref": "source"
              },
              "max_remaining_sanity": 4
            }
          }
        }
      },
      "op": "ge",
      "right": {
        "lit": 1
      }
    }
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "ref": "source"
          },
          "lifetime": "while_in_play",
          "stat": "enemy_fight",
          "op": "add",
          "value": 1
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "ref": "source"
          },
          "lifetime": "while_in_play",
          "stat": "enemy_evade",
          "op": "add",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 01177 Yithian Observer — `forced`.
pub const YITHIAN_OBSERVER_01177_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.enemy.attack",
    "slot": "simultaneous", "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
          "cmp": {
            "left": {
              "count": {
                "set": {
                  "cards_in_hand_of": {
                    "step": "target"
                  }
                }
              }
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.effect.discard_card",
            "env": {
              "investigator": {
                "step": "target"
              },
              "zone": "hand",
              "amount": 1,
              "random": "true"
            }
          }
        },
        "else": {
          "and": {
            "left": {
              "flow": {
                "flow_id": "seq.effect.register",
                "env": {
                  "bearer": {
                    "ref": "source"
                  },
                  "lifetime": "duration",
                  "duration": "this_attack",
                  "plan_kind": "attack_damage",
                  "op": "add",
                  "value": 1
                }
              }
            },
            "right": {
              "flow": {
                "flow_id": "seq.effect.register",
                "env": {
                  "bearer": {
                    "ref": "source"
                  },
                  "lifetime": "duration",
                  "duration": "this_attack",
                  "plan_kind": "attack_horror",
                  "op": "add",
                  "value": 1
                }
              }
            }
          }
        }
      }
    }
  ]
}"#;

/// 01179 Relentless Dark Young — `forced`.
pub const RELENTLESS_DARK_YOUNG_01179_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.framework.round_boundary",
    "slot": "simultaneous", "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "step": "boundary"
      },
      {
        "lit": "ends"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.heal",
        "env": {
          "kind": "damage",
          "amount": 2,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01105 What's Going On?! — `forced` · agenda advance.
pub const WHATS_GOING_ON_01105_AGENDA_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.agenda.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "01105:lead_choice",
        "kind": "choose_branch",
        "bind_key": "agenda_choice",
        "candidates": {
          "options": [
            "all_discard_random",
            "lead_horror_2"
          ]
        },
        "cont": {
          "if": {
            "pred": {
              "eq": [
                {
                  "memory": {
                    "key": "agenda_choice"
                  }
                },
                {
                  "lit": "all_discard_random"
                }
              ]
            },
            "then": {
              "flow": {
                "flow_id": "seq.effect.discard_card",
                "env": {
                  "investigator": {
                    "each_in": "investigators_in_game"
                  },
                  "zone": "hand",
                  "amount": 1,
                  "random": "true"
                }
              }
            },
            "else": {
              "flow": {
                "flow_id": "seq.effect.deal",
                "env": {
                  "kind": "horror",
                  "amount": 2,
                  "target": "lead_investigator"
                }
              }
            }
          }
        }
      }
    }
  ]
}"#;

/// 01106 Rise of the Ghouls — `forced` · agenda advance.
pub const RISE_OF_THE_GHOULS_01106_AGENDA_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.agenda.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.search",
        "env": {
          "investigator": "lead_investigator",
          "deck": "encounter_deck",
          "include_discard": "true",
          "discard_until_trait": "Ghoul",
          "outcome": "draw",
          "shuffle": "true"
        }
      }
    }
  ]
}"#;

/// 01107 They're Getting Out! — `forced`×2 + agenda advance.
pub const THEYRE_GETTING_OUT_01107_FORCED_0_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.framework.phase_boundary",
    "slot": "simultaneous", "timing_word": "when"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "phase"
          },
          {
            "lit": "enemy"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "boundary"
          },
          {
            "lit": "ends"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.move",
        "env": {
          "move_kind": "move",
          "subject_unengaged_trait": "Ghoul",
          "towards": "01115"
        }
      }
    }
  ]
}"#;

/// 01107 They're Getting Out! — `forced`×2 + agenda advance.
pub const THEYRE_GETTING_OUT_01107_FORCED_1_JSON: &str = r#"{
  "ability_id": "forced:1",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.framework.round_boundary",
    "slot": "simultaneous", "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "step": "boundary"
      },
      {
        "lit": "ends"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.place_doom",
        "env": {
          "target": {
            "ref": "source"
          },
          "per_ghoul_in": "01112,01115"
        }
      }
    }
  ]
}"#;

/// 01107 They're Getting Out! — `forced`×2 + agenda advance.
pub const THEYRE_GETTING_OUT_01107_ADVANCE_JSON: &str = r#"{
  "ability_id": "forced:2",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.agenda.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.scenario.resolution",
        "env": {
          "resolution_act_1_2": "R3",
          "act_3_trauma": 1
        }
      }
    }
  ]
}"#;

/// 01143 Arkham Woods (Agenda 1) — `forced` · agenda advance.
pub const ARKHAM_WOODS_01143_AGENDA_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.agenda.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "then": {
        "before": {
          "flow": {
            "flow_id": "seq.effect.search",
            "env": {
              "deck": "encounter_deck",
              "include_discard": "true",
              "discard_until_trait": "Monster",
              "spawn_at": "01149",
              "bind_picked": "spawned_monster"
            }
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.effect.place_doom",
            "env": {
              "amount": 1,
              "target": "memory:spawned_monster"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01144 The Ritual Begins — `constant` + agenda advance.
pub const THE_RITUAL_BEGINS_01144_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "each_in": {
              "matching": {
                "entity": "enemy",
                "zones": [
                  "play"
                ]
              }
            }
          },
          "lifetime": "while_in_play",
          "stat": "enemy_fight",
          "op": "add",
          "value": 1
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "each_in": {
              "matching": {
                "entity": "enemy",
                "zones": [
                  "play"
                ]
              }
            }
          },
          "lifetime": "while_in_play",
          "stat": "enemy_evade",
          "op": "add",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 01144 The Ritual Begins — `constant` + agenda advance.
pub const THE_RITUAL_BEGINS_01144_ADVANCE_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.agenda.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "difficulty": 6,
          "investigator": {
            "each_in": "investigators_in_game"
          }
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.search",
                      "env": {
                        "deck": "collection",
                        "trait": "Madness",
                        "weakness": "true",
                        "outcome": "add_to_hand"
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

/// 01145 Vengeance Awaits — `forced` · agenda advance.
pub const VENGEANCE_AWAITS_01145_AGENDA_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.agenda.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.zone.move",
        "env": {
          "subject": "01157",
          "destination": "01156",
          "ensure_location": "01156",
          "on_defeat_resolution": "R2"
        }
      }
    }
  ]
}"#;

/// 01108 Trapped — `forced` · act advance.
pub const TRAPPED_01108_ACT_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.act.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.zone.move",
        "env": {
          "subjects": "01112,01113,01114,01115",
          "destination": "in_play"
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": {
            "each_in": {
              "matching": {
                "entity": "enemy",
                "at": {
                  "lit": "01111"
                }
              }
            }
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.move",
        "env": {
          "move_kind": "move_to",
          "subject": {
            "each_in": "investigators_in_game"
          },
          "destination": "01112"
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.remove_from_game",
        "env": {
          "card": "01111"
        }
      }
    }
  ]
}"#;

/// 01109 The Barrier — `forced` · act advance.
pub const THE_BARRIER_01109_ACT_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.act.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.zone.move",
        "env": {
          "subject": "01117",
          "destination": "01115"
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.zone.move",
        "env": {
          "subject": "01116",
          "destination": "01112"
        }
      }
    }
  ]
}"#;

/// 01110 What Have You Done? — `forced` · act advance.
pub const WHAT_HAVE_YOU_DONE_01110_ACT_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.act.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "01110:resolution",
        "kind": "choose_branch",
        "bind_key": "res_choice",
        "candidates": {
          "options": [
            "R1",
            "R2"
          ]
        },
        "cont": {
          "flow": {
            "flow_id": "seq.scenario.resolution",
            "env": {
              "resolution": "memory:res_choice"
            }
          }
        }
      }
    }
  ]
}"#;

/// 01123 Uncovering the Conspiracy — `action` + act advance.
pub const UNCOVERING_THE_CONSPIRACY_01123_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_clue",
        "env": {
          "per_investigator": 2,
          "group": "true"
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw.encounter",
        "env": {
          "amount": 1,
          "deck": "cultist_deck"
        }
      }
    }
  ]
}"#;

/// 01123 Uncovering the Conspiracy — `action` + act advance.
pub const UNCOVERING_THE_CONSPIRACY_01123_ADVANCE_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.act.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.scenario.resolution",
        "env": {
          "resolution": "R1"
        }
      }
    }
  ]
}"#;

/// 01146 Investigating the Trail — `forced` · act advance.
pub const INVESTIGATING_THE_TRAIL_01146_ACT_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.act.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.zone.move",
        "env": {
          "subject": "01156",
          "destination": "in_play"
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.search",
        "env": {
          "deck": "collection",
          "campaign_log_key": "cultists_who_got_away",
          "spawn_at": "01149"
        }
      }
    }
  ]
}"#;

/// 01147 Into the Darkness — `forced` · act advance.
pub const INTO_THE_DARKNESS_01147_ACT_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.act.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.search",
        "env": {
          "deck": "encounter_deck",
          "include_discard": "true",
          "discard_until_enemy_count": "1_or_2_if_3p",
          "spawn_at": "01156"
        }
      }
    }
  ]
}"#;

/// 01148 Disrupting the Ritual — `action` + act advance.
pub const DISRUPTING_THE_RITUAL_01148_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_clue",
        "env": {
          "amount": 1,
          "investigator": "triggerer"
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "01148:skill_choice",
        "kind": "choose_branch",
        "bind_key": "ritual_skill",
        "candidates": {
          "options": [
            "willpower",
            "agility"
          ]
        },
        "cont": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "memory:ritual_skill",
              "difficulty": 3,
              "investigator": "triggerer"
            },
            "inserts": [
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": true
                      },
                      "then": {
                        "flow": {
                          "flow_id": "seq.effect.place_clue",
                          "env": {
                            "amount": 1,
                            "to": {
                              "ref": "source"
                            }
                          }
                        }
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            ]
          }
        }
      }
    }
  ]
}"#;

/// 01148 Disrupting the Ritual — `action` + act advance.
pub const DISRUPTING_THE_RITUAL_01148_ADVANCE_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.act.advance",
    "slot": "resolve"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.scenario.resolution",
        "env": {
          "resolution": "R1"
        }
      }
    }
  ]
}"#;


/// === Revised Core Keyword Abilities — Uses (16), Discard-if-empty (5), Fast assets (3), Skill commit constraints (6) ===

/// 01506 Uses (4 ammo) — keyword enter-play place_token.
pub const ROLANDS_38_SPECIAL_01506_USES_KEYWORD_JSON: &str = r#"{
  "ability_id": "keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.zone.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.place_token",
        "env": {
          "token": "ammo",
          "amount": 4,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01516 Uses (4 ammo) — keyword enter-play place_token.
pub const AUTOMATIC_45_01516_USES_KEYWORD_JSON: &str = r#"{
  "ability_id": "keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.zone.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.place_token",
        "env": {
          "token": "ammo",
          "amount": 4,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01519 Uses (3 supply) — keyword enter-play place_token.
pub const FIRST_AID_01519_USES_KEYWORD_JSON: &str = r#"{
  "ability_id": "keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.zone.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.place_token",
        "env": {
          "token": "supply",
          "amount": 3,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01519 If no supply, discard it — constant.
pub const FIRST_AID_01519_DISCARD_EMPTY_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:discard_if_empty",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "ref": "source"
          },
          "lifetime": "while_in_play",
          "discard_if_zero_token": "supply"
        }
      }
    }
  ]
}"#;

/// 01529 Uses (2 ammo) — keyword enter-play place_token.
pub const SHOTGUN_01529_USES_KEYWORD_JSON: &str = r#"{
  "ability_id": "keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.zone.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.place_token",
        "env": {
          "token": "ammo",
          "amount": 2,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01547 Uses (3 ammo) — keyword enter-play place_token.
pub const DERRINGER_41_01547_USES_KEYWORD_JSON: &str = r#"{
  "ability_id": "keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.zone.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.place_token",
        "env": {
          "token": "ammo",
          "amount": 3,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01558 Uses (4 secret) — keyword enter-play place_token.
pub const FORBIDDEN_KNOWLEDGE_01558_USES_KEYWORD_JSON: &str = r#"{
  "ability_id": "keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.zone.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.place_token",
        "env": {
          "token": "secret",
          "amount": 4,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01558 If no secret, discard it — constant.
pub const FORBIDDEN_KNOWLEDGE_01558_DISCARD_EMPTY_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:discard_if_empty",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "ref": "source"
          },
          "lifetime": "while_in_play",
          "discard_if_zero_token": "secret"
        }
      }
    }
  ]
}"#;

/// 01560 Uses (4 charge) — keyword enter-play place_token.
pub const SHRIVELLING_01560_USES_KEYWORD_JSON: &str = r#"{
  "ability_id": "keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.zone.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.place_token",
        "env": {
          "token": "charge",
          "amount": 4,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01561 Uses (3 charge) — keyword enter-play place_token.
pub const SCRYING_01561_USES_KEYWORD_JSON: &str = r#"{
  "ability_id": "keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.zone.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.place_token",
        "env": {
          "token": "charge",
          "amount": 3,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01571 Uses (4 charge) — keyword enter-play place_token.
pub const GROTESQUE_STATUE_01571_USES_KEYWORD_JSON: &str = r#"{
  "ability_id": "keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.zone.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.place_token",
        "env": {
          "token": "charge",
          "amount": 4,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01571 If no charge, discard it — constant.
pub const GROTESQUE_STATUE_01571_DISCARD_EMPTY_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:discard_if_empty",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "ref": "source"
          },
          "lifetime": "while_in_play",
          "discard_if_zero_token": "charge"
        }
      }
    }
  ]
}"#;

/// 01587 Uses (3 supply) — keyword enter-play place_token.
pub const FLASHLIGHT_01587_USES_KEYWORD_JSON: &str = r#"{
  "ability_id": "keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.zone.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.place_token",
        "env": {
          "token": "supply",
          "amount": 3,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01683 Uses (4 supply) — keyword enter-play place_token.
pub const FIRST_AID_01683_USES_KEYWORD_JSON: &str = r#"{
  "ability_id": "keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.zone.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.place_token",
        "env": {
          "token": "supply",
          "amount": 4,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01683 If no supply, discard it — constant.
pub const FIRST_AID_01683_DISCARD_EMPTY_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:discard_if_empty",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "ref": "source"
          },
          "lifetime": "while_in_play",
          "discard_if_zero_token": "supply"
        }
      }
    }
  ]
}"#;

/// 01686 Uses (2 secret) — keyword enter-play place_token.
pub const OLD_BOOK_OF_LORE_01686_USES_KEYWORD_JSON: &str = r#"{
  "ability_id": "keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.zone.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.place_token",
        "env": {
          "token": "secret",
          "amount": 2,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01687 Uses (3 supply) — keyword enter-play place_token.
pub const LOCKPICKS_01687_USES_KEYWORD_JSON: &str = r#"{
  "ability_id": "keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.zone.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.place_token",
        "env": {
          "token": "supply",
          "amount": 3,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01687 If no supply, discard it — constant.
pub const LOCKPICKS_01687_DISCARD_EMPTY_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:discard_if_empty",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "ref": "source"
          },
          "lifetime": "while_in_play",
          "discard_if_zero_token": "supply"
        }
      }
    }
  ]
}"#;

/// 01688 Uses (3 ammo) — keyword enter-play place_token.
pub const DERRINGER_41_01688_USES_KEYWORD_JSON: &str = r#"{
  "ability_id": "keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.zone.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.place_token",
        "env": {
          "token": "ammo",
          "amount": 3,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01689 Uses (3 charge) — keyword enter-play place_token.
pub const RITE_OF_SEEKING_01689_USES_KEYWORD_JSON: &str = r#"{
  "ability_id": "keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.zone.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.place_token",
        "env": {
          "token": "charge",
          "amount": 3,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01690 Uses (3 charge) — keyword enter-play place_token.
pub const SCRYING_01690_USES_KEYWORD_JSON: &str = r#"{
  "ability_id": "keyword:uses",
  "ability_kind": "keyword",
  "hook": {
    "flow_id": "seq.zone.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.place_token",
        "env": {
          "token": "charge",
          "amount": 3,
          "target": {
            "ref": "source"
          }
        }
      }
    }
  ]
}"#;

/// 01530 Fast. — play_form fast_window.
pub const MAGNIFYING_GLASS_01530_FAST_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_window",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "empty": null
    }
  ]
}"#;

/// 01540 Fast. — play_form fast_window.
pub const MAGNIFYING_GLASS_01540_FAST_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_window",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "empty": null
    }
  ]
}"#;

/// 01544 Fast. — play_form fast_window.
pub const SWITCHBLADE_01544_FAST_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_window",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "empty": null
    }
  ]
}"#;

/// 01589 Max 1 committed per skill test — constant.
pub const GUTS_01589_MAX_COMMIT_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:max_committed",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "ref": "source"
          },
          "lifetime": "while_in_hand",
          "max_committed_per_test": 1
        }
      }
    }
  ]
}"#;

/// 01590 Max 1 committed per skill test — constant.
pub const PERCEPTION_01590_MAX_COMMIT_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:max_committed",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "ref": "source"
          },
          "lifetime": "while_in_hand",
          "max_committed_per_test": 1
        }
      }
    }
  ]
}"#;

/// 01591 Max 1 committed per skill test — constant.
pub const OVERPOWER_01591_MAX_COMMIT_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:max_committed",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "ref": "source"
          },
          "lifetime": "while_in_hand",
          "max_committed_per_test": 1
        }
      }
    }
  ]
}"#;

/// 01592 Max 1 committed per skill test — constant.
pub const MANUAL_DEXTERITY_01592_MAX_COMMIT_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:max_committed",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "ref": "source"
          },
          "lifetime": "while_in_hand",
          "max_committed_per_test": 1
        }
      }
    }
  ]
}"#;

/// 01593 Max 1 committed per skill test — constant.
pub const UNEXPECTED_COURAGE_01593_MAX_COMMIT_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:max_committed",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "ref": "source"
          },
          "lifetime": "while_in_hand",
          "max_committed_per_test": 1
        }
      }
    }
  ]
}"#;

/// 01553 Commit only to a skill test you are performing — constant.
pub const OPPORTUNIST_01553_COMMIT_ONLY_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:commit_only",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": {
            "ref": "source"
          },
          "lifetime": "while_in_hand",
          "commit_only": "performing_is_controller"
        }
      }
    }
  ]
}"#;

/// 12158 Downpour — agility (3); ST.7 fail-by-each: lose 1 action **or** place clue.
pub const DOWNPOUR_12158_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "agility",
          "difficulty": 3
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "repeat": {
                      "times": {
                        "step": "fail_by"
                      },
                      "body": [
                        {
                          "ask": {
                            "ask_id": "12158:fail_by",
                            "kind": "choose_branch",
                            "bind_key": "fail_by_choice",
                            "cont": {
                              "if": {
                                "pred": {
                                  "eq": [
                                    {
                                      "memory": {
                                        "key": "fail_by_choice"
                                      }
                                    },
                                    {
                                      "lit": "action"
                                    }
                                  ]
                                },
                                "then": {
                                  "flow": {
                                    "flow_id": "seq.effect.lose_action",
                                    "env": {
                                      "amount": 1,
                                      "investigator": "controller"
                                    }
                                  }
                                },
                                "else": {
                                  "flow": {
                                    "flow_id": "seq.effect.place_clue",
                                    "env": {
                                      "amount": 1,
                                      "from": "controller",
                                      "to": {
                                        "location_of": {
                                          "ref": "controller"
                                        }
                                      }
                                    }
                                  }
                                }
                              }
                            },
                            "candidates": {
                              "options": [
                                "action",
                                "clue"
                              ]
                            }
                          }
                        }
                      ]
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

/// 12158 ST.7 `on_fail_by_each` companion.
pub const DOWNPOUR_12158_ST7_FAIL_BY_EACH_JSON: &str = r#"[
  {
    "ask": {
      "ask_id": "12158:fail_by",
      "kind": "choose_branch",
      "bind_key": "fail_by_choice",
      "cont": {
        "if": {
          "pred": {
            "eq": [
              {
                "memory": {
                  "key": "fail_by_choice"
                }
              },
              {
                "lit": "action"
              }
            ]
          },
          "then": {
            "flow": {
              "flow_id": "seq.effect.lose_action",
              "env": {
                "amount": 1,
                "investigator": "controller"
              }
            }
          },
          "else": {
            "flow": {
              "flow_id": "seq.effect.place_clue",
              "env": {
                "amount": 1,
                "from": "controller",
                "to": {
                  "location_of": {
                    "ref": "controller"
                  }
                }
              }
            }
          }
        }
      },
      "candidates": {
        "options": [
          "action",
          "clue"
        ]
      }
    }
  }
]"#;

/// 12165 Crossfire — agility (3); ST.7 on_fail: each at location takes 1 damage.
pub const CROSSFIRE_12165_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "agility",
          "difficulty": 3
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.deal",
                      "env": {
                        "kind": "damage",
                        "amount": 1,
                        "target": {
                          "each_in": {
                            "matching": {
                              "entity": "investigator",
                              "at": {
                                "location_of": {
                                  "ref": "controller"
                                }
                              }
                            }
                          }
                        }
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

/// 12165 ST.7 `on_fail` companion EffectBody.
pub const CROSSFIRE_12165_ST7_ON_FAIL_JSON: &str = r#"[
  {
    "flow": {
      "flow_id": "seq.effect.deal",
      "env": {
        "kind": "damage",
        "amount": 1,
        "target": {
          "each_in": {
            "matching": {
              "entity": "investigator",
              "at": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      }
    }
  }
]"#;

/// 12019 M1911 — activate: spend 1 action + 1 ammo → Fight with +1 combat / +1 damage.
///
/// Printed `Uses (4 ammo)` is definition uses, **not** this AbilitySpec.
/// Activate channel: printed `[action]`/N actions → channel FoldCost (not costs);
/// ammo colon fee → perform `spend_token` in costs.
pub const M1911_12019_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_token",
        "env": {
          "token": "ammo",
          "amount": 1,
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.action.fight",
        "env": {
          "skill": "combat",
          "skill_modifier": 1,
          "damage_bonus": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// 12160 Raising Suspicions — place doom on nearest undoomed enemy; else surge.
///
/// Seq: Nest place_doom → If `created_eq{prev,0}` then register surge.
pub const RAISING_SUSPICIONS_12160_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "seq": [
        {
          "flow": {
            "flow_id": "seq.effect.place_doom",
            "env": {
              "amount": 1,
              "target": "nearest_enemy_without_doom"
            }
          }
        },
        {
          "if": {
            "pred": {
              "created_eq": {
                "step": "prev",
                "n": 0
              }
            },
            "then": {
              "flow": {
                "flow_id": "seq.effect.register",
                "env": {
                  "template": "keyword_surge",
                  "bearer": "self"
                }
              }
            },
            "else": {
              "pass": null
            }
          }
        }
      ]
    }
  ]
}"#;

/// 12120 Orne Library — `[action][action]` Draw 3 cards (once per game).
pub const ORNE_LIBRARY_12120_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": {
    "once_per": "game"
  },
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw.investigator",
        "env": {
          "amount": 3,
          "investigator": "triggerer"
        }
      }
    }
  ]
}"#;

/// 12117 Dormitories — `[action]` Heal 1 damage and 1 horror (once per game).
pub const DORMITORIES_12117_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": {
    "once_per": "game"
  },
  "costs": [],
  "effects": [
    {
      "seq": [
        {
          "flow": {
            "flow_id": "seq.effect.heal",
            "env": {
              "kind": "damage",
              "amount": 1,
              "investigator": "triggerer"
            }
          }
        },
        {
          "flow": {
            "flow_id": "seq.effect.heal",
            "env": {
              "kind": "horror",
              "amount": 1,
              "investigator": "triggerer"
            }
          }
        }
      ]
    }
  ]
}"#;

/// 12119 Warren Observatory — reaction after discover at this location → draw 1
/// (once per round).
pub const WARREN_OBSERVATORY_12119_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.effect.discover_clue",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "step": "location"
      },
      {
        "location_of": {
          "ref": "source"
        }
      }
    ]
  },
  "limit": {
    "once_per": "round"
  },
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw.investigator",
        "env": {
          "amount": 1,
          "investigator": "triggerer"
        }
      }
    }
  ]
}"#;

/// 12118 Science Hall — Forced after discover here → choose discard 1 from hand.
pub const SCIENCE_HALL_12118_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.discover_clue",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "step": "location"
      },
      {
        "location_of": {
          "ref": "source"
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "12118:discard_hand",
        "kind": "discard_select",
        "bind_key": "discarded_card",
        "cont": {
          "flow": {
            "flow_id": "seq.effect.discard_card",
            "env": {
              "from": "hand",
              "amount": 1,
              "mode": "chosen",
              "card": "memory:discarded_card",
              "investigator": "triggerer"
            }
          }
        },
        "candidates": {
          "filter": {
            "entity": "card",
            "zones": [
              "hand"
            ],
            "owned_by": {
              "ref": "triggerer"
            }
          }
        }
      }
    }
  ]
}"#;

/// 12116 Miskatonic Quad — free during your turn (1–2 inv game): move to connecting.
///
/// *During your turn* → `Eq(triggerer, active_investigator)` And inv-count Any.
/// Location has no controller; *you* = triggerer.
/// Group limit once per round is **not** in LimitIr yet → `once_per: round`
/// (individual) as provisional; group scope is a schema gap.
pub const MISKATONIC_QUAD_12116_FREE_JSON: &str = r#"{
  "ability_id": "free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "ref": "triggerer"
          },
          {
            "ref": "active_investigator"
          }
        ]
      },
      {
        "any": [
          {
            "cmp": {
              "left": {
                "count": {
                  "set": "investigators_in_game"
                }
              },
              "op": "eq",
              "right": {
                "lit": 1
              }
            }
          },
          {
            "cmp": {
              "left": {
                "count": {
                  "set": "investigators_in_game"
                }
              },
              "op": "eq",
              "right": {
                "lit": 2
              }
            }
          }
        ]
      }
    ]
  },
  "limit": {
    "once_per": "round"
  },
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "12116:move_connecting",
        "kind": "target_entity",
        "bind_key": "picked_location",
        "cont": {
          "flow": {
            "flow_id": "seq.effect.move",
            "env": {
              "move_kind": "move",
              "subject": "triggerer",
              "destination": "memory:picked_location"
            }
          }
        },
        "candidates": {
          "filter": {
            "entity": "location",
            "at": {
              "connecting_to": {
                "ref": "source"
              }
            }
          }
        }
      }
    }
  ]
}"#;

/// 12113 Your Friend's Room — Engage connecting enemy without AOO.
///
/// Seq: register SKIP_AOO → Ask enemy → suppress auto-engage → move_to → engage.
pub const YOUR_FRIENDS_ROOM_12113_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "seq": [
        {
          "flow": {
            "flow_id": "seq.effect.register",
            "env": {
              "template": "skip_aoo",
              "bearer": "triggerer",
              "scope": "this_action"
            }
          }
        },
        {
          "ask": {
            "ask_id": "12113:engage_connecting",
            "kind": "target_entity",
            "bind_key": "picked_enemy",
            "cont": {
              "seq": [
                {
                  "flow": {
                    "flow_id": "seq.effect.register",
                    "env": {
                      "template": "suppress_auto_engage",
                      "enemy": "memory:picked_enemy",
                      "scope": "this_action"
                    }
                  }
                },
                {
                  "flow": {
                    "flow_id": "seq.effect.move",
                    "env": {
                      "move_kind": "move_to",
                      "subject": "memory:picked_enemy",
                      "destination": {
                        "location_of": {
                          "ref": "source"
                        }
                      }
                    }
                  }
                },
                {
                  "flow": {
                    "flow_id": "seq.engage",
                    "env": {
                      "mode": "effect",
                      "enemy": "memory:picked_enemy",
                      "investigator": "triggerer"
                    }
                  }
                }
              ]
            },
            "candidates": {
              "filter": {
                "entity": "enemy",
                "at": {
                  "connecting_to": {
                    "ref": "source"
                  }
                }
              }
            }
          }
        }
      ]
    }
  ]
}"#;

/// 12122 Hellhound — Forced after phase attack on you → discard 1 controlled asset.
///
/// Hunter = keyword mount. Cond `eq(step.attack_kind, lit phase)` forced by printed
/// "during the enemy phase".
pub const HELLHOUND_12122_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.enemy.attack",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "target"
          },
          {
            "ref": "controller"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "attack_kind"
          },
          {
            "lit": "phase"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "12122:discard_asset",
        "kind": "discard_select",
        "bind_key": "discarded_asset",
        "cont": {
          "flow": {
            "flow_id": "seq.effect.discard_card",
            "env": {
              "card": "memory:discarded_asset",
              "amount": 1,
              "mode": "chosen",
              "investigator": "controller"
            }
          }
        },
        "candidates": {
          "filter": {
            "entity": "card",
            "card_types": [
              "asset"
            ],
            "zones": [
              "play"
            ],
            "owned_by": {
              "ref": "controller"
            }
          }
        }
      }
    }
  ]
}"#;

/// 12125 Unspeakable Truths — threat-area revelation + discover Forced + action discard.
///
/// "Limit 1 per investigator" is holding/deck limit, not AbilitySpec LimitIr.
pub const UNSPEAKABLE_TRUTHS_12125_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.zone.move",
        "env": {
          "card": "self",
          "to": {
            "threat_area_of": {
              "ref": "controller"
            }
          }
        }
      }
    }
  ]
}"#;

pub const UNSPEAKABLE_TRUTHS_12125_FORCED_JSON: &str = r#"{
  "ability_id": "forced:1",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.discover_clue",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "horror",
          "amount": 1,
          "target": "controller"
        }
      }
    }
  ]
}"#;

pub const UNSPEAKABLE_TRUTHS_12125_ACTION_JSON: &str = r#"{
  "ability_id": "action:2",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": "self"
        }
      }
    }
  ]
}"#;

/// 12130 Noxious Smoke — revelation: choose willpower/agility (3); fail-by-each damage.
pub const NOXIOUS_SMOKE_12130_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "12130:skill",
        "kind": "choose_branch",
        "bind_key": "picked_skill",
        "cont": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "memory:picked_skill",
              "difficulty": 3
            },
            "inserts": [
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": false
                      },
                      "then": {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "damage",
                            "amount": {
                              "step": "fail_by"
                            },
                            "target": "controller"
                          }
                        }
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            ]
          }
        },
        "candidates": {
          "options": [
            "willpower",
            "agility"
          ]
        }
      }
    }
  ]
}"#;

/// 12130 ST.7 merged for-each (FAQ 2.23): take_damage amount=`fail_by`.
pub const NOXIOUS_SMOKE_12130_ST7_FAIL_BY_EACH_JSON: &str = r#"[
  {
    "flow": {
      "flow_id": "seq.effect.deal",
      "env": {
        "kind": "damage",
        "amount": {
          "step": "fail_by"
        },
        "target": "controller"
      }
    }
  }
]"#;

/// 12192 Putrid Vapors — revelation agility(3); on fail: horror + discard non-story asset.
pub const PUTRID_VAPORS_12192_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "agility",
          "difficulty": 3
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "seq": [
                      {
                        "flow": {
                          "flow_id": "seq.effect.deal",
                          "env": {
                            "kind": "horror",
                            "amount": 1,
                            "target": "controller"
                          }
                        }
                      },
                      {
                        "ask": {
                          "ask_id": "12192:discard_asset",
                          "kind": "discard_select",
                          "bind_key": "discarded_asset",
                          "cont": {
                            "flow": {
                              "flow_id": "seq.effect.discard_card",
                              "env": {
                                "card": "memory:discarded_asset",
                                "amount": 1,
                                "mode": "chosen",
                                "investigator": "controller"
                              }
                            }
                          },
                          "candidates": {
                            "filter": {
                              "entity": "card",
                              "card_types": [
                                "asset"
                              ],
                              "zones": [
                                "play"
                              ],
                              "owned_by": {
                                "ref": "controller"
                              },
                              "story": false
                            }
                          }
                        }
                      }
                    ]
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

/// 12192 ST.7 `on_fail` companion.
pub const PUTRID_VAPORS_12192_ST7_ON_FAIL_JSON: &str = r#"[
  {
    "seq": [
      {
        "flow": {
          "flow_id": "seq.effect.deal",
          "env": {
            "kind": "horror",
            "amount": 1,
            "target": "controller"
          }
        }
      },
      {
        "ask": {
          "ask_id": "12192:discard_asset",
          "kind": "discard_select",
          "bind_key": "discarded_asset",
          "cont": {
            "flow": {
              "flow_id": "seq.effect.discard_card",
              "env": {
                "card": "memory:discarded_asset",
                "amount": 1,
                "mode": "chosen",
                "investigator": "controller"
              }
            }
          },
          "candidates": {
            "filter": {
              "entity": "card",
              "card_types": [
                "asset"
              ],
              "zones": [
                "play"
              ],
              "owned_by": {
                "ref": "controller"
              },
              "story": false
            }
          }
        }
      }
    ]
  }
]"#;

/// 12151 Merchant District — same free move tree as 12116 (*during your turn*).
///
/// Location *you* = `triggerer` (not controller).
pub const MERCHANT_DISTRICT_12151_FREE_JSON: &str = r#"{
  "ability_id": "free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "ref": "triggerer"
          },
          {
            "ref": "active_investigator"
          }
        ]
      },
      {
        "any": [
          {
            "cmp": {
              "left": {
                "count": {
                  "set": "investigators_in_game"
                }
              },
              "op": "eq",
              "right": {
                "lit": 1
              }
            }
          },
          {
            "cmp": {
              "left": {
                "count": {
                  "set": "investigators_in_game"
                }
              },
              "op": "eq",
              "right": {
                "lit": 2
              }
            }
          }
        ]
      }
    ]
  },
  "limit": {
    "once_per": "round"
  },
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "12151:move_connecting",
        "kind": "target_entity",
        "bind_key": "picked_location",
        "cont": {
          "flow": {
            "flow_id": "seq.effect.move",
            "env": {
              "move_kind": "move",
              "subject": "triggerer",
              "destination": "memory:picked_location"
            }
          }
        },
        "candidates": {
          "filter": {
            "entity": "location",
            "at": {
              "connecting_to": {
                "ref": "source"
              }
            }
          }
        }
      }
    }
  ]
}"#;

/// 12008 Covert Ops — after evade: exhaust → draw **or** move connecting.
pub const COVERT_OPS_12008_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.effect.evade",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "12008:draw_or_move",
        "kind": "choose_branch",
        "bind_key": "covert_choice",
        "cont": {
          "if": {
            "pred": {
              "eq": [
                {
                  "memory": {
                    "key": "covert_choice"
                  }
                },
                {
                  "lit": "draw"
                }
              ]
            },
            "then": {
              "flow": {
                "flow_id": "seq.draw.investigator",
                "env": {
                  "amount": 1,
                  "investigator": "controller"
                }
              }
            },
            "else": {
              "ask": {
                "ask_id": "12008:move_connecting",
                "kind": "target_entity",
                "bind_key": "picked_location",
                "cont": {
                  "flow": {
                    "flow_id": "seq.effect.move",
                    "env": {
                      "move_kind": "move",
                      "subject": "controller",
                      "destination": "memory:picked_location"
                    }
                  }
                },
                "candidates": {
                  "filter": {
                    "entity": "location",
                    "at": {
                      "connecting_to": {
                        "ref": "controller"
                      }
                    }
                  }
                }
              }
            }
          }
        },
        "candidates": {
          "options": [
            "draw",
            "move"
          ]
        }
      }
    }
  ]
}"#;

/// 12016 Bodyguard — when defeated: deal 1 damage to an enemy at your location.
///
/// "May be assigned damage…" Constant/assign mount is **not** this AbilitySpec.
pub const BODYGUARD_12016_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.effect.defeat",
    "slot": "simultaneous", "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "12016:damage_enemy",
        "kind": "target_entity",
        "bind_key": "picked_enemy",
        "cont": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "damage",
              "amount": 1,
              "target": "memory:picked_enemy"
            }
          }
        },
        "candidates": {
          "filter": {
            "entity": "enemy",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        }
      }
    }
  ]
}"#;

/// 12027 Bodyguard — same tree as 12016 with 2 damage.
pub const BODYGUARD_12027_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.effect.defeat",
    "slot": "simultaneous", "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "12027:damage_enemy",
        "kind": "target_entity",
        "bind_key": "picked_enemy",
        "cont": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "damage",
              "amount": 2,
              "target": "memory:picked_enemy"
            }
          }
        },
        "candidates": {
          "filter": {
            "entity": "enemy",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        }
      }
    }
  ]
}"#;

/// 12191 Unnatural Decay — willpower(4); on fail: doom on asset **or** take 2 damage.
pub const UNNATURAL_DECAY_12191_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "difficulty": 4
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "ask": {
                      "ask_id": "12191:fail",
                      "kind": "choose_branch",
                      "bind_key": "fail_choice",
                      "cont": {
                        "if": {
                          "pred": {
                            "eq": [
                              {
                                "memory": {
                                  "key": "fail_choice"
                                }
                              },
                              {
                                "lit": "doom_asset"
                              }
                            ]
                          },
                          "then": {
                            "ask": {
                              "ask_id": "12191:pick_asset",
                              "kind": "target_entity",
                              "bind_key": "picked_asset",
                              "cont": {
                                "flow": {
                                  "flow_id": "seq.effect.place_doom",
                                  "env": {
                                    "amount": 1,
                                    "target": "memory:picked_asset"
                                  }
                                }
                              },
                              "candidates": {
                                "filter": {
                                  "entity": "card",
                                  "card_types": [
                                    "asset"
                                  ],
                                  "zones": [
                                    "play"
                                  ],
                                  "owned_by": {
                                    "ref": "controller"
                                  }
                                }
                              }
                            }
                          },
                          "else": {
                            "flow": {
                              "flow_id": "seq.effect.deal",
                              "env": {
                                "kind": "damage",
                                "amount": 2,
                                "target": "controller"
                              }
                            }
                          }
                        }
                      },
                      "candidates": {
                        "options": [
                          "doom_asset",
                          "damage"
                        ]
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

pub const UNNATURAL_DECAY_12191_ST7_ON_FAIL_JSON: &str = r#"[
  {
    "ask": {
      "ask_id": "12191:fail",
      "kind": "choose_branch",
      "bind_key": "fail_choice",
      "cont": {
        "if": {
          "pred": {
            "eq": [
              {
                "memory": {
                  "key": "fail_choice"
                }
              },
              {
                "lit": "doom_asset"
              }
            ]
          },
          "then": {
            "ask": {
              "ask_id": "12191:pick_asset",
              "kind": "target_entity",
              "bind_key": "picked_asset",
              "cont": {
                "flow": {
                  "flow_id": "seq.effect.place_doom",
                  "env": {
                    "amount": 1,
                    "target": "memory:picked_asset"
                  }
                }
              },
              "candidates": {
                "filter": {
                  "entity": "card",
                  "card_types": [
                    "asset"
                  ],
                  "zones": [
                    "play"
                  ],
                  "owned_by": {
                    "ref": "controller"
                  }
                }
              }
            }
          },
          "else": {
            "flow": {
              "flow_id": "seq.effect.deal",
              "env": {
                "kind": "damage",
                "amount": 2,
                "target": "controller"
              }
            }
          }
        }
      },
      "candidates": {
        "options": [
          "doom_asset",
          "damage"
        ]
      }
    }
  }
]"#;

/// 12009 Black Chamber Operative — after evade: place clue or ready→engage→attack.
///
/// Hunter / Prey = keyword mounts.
pub const BLACK_CHAMBER_12009_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.evade",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "seq": [
        {
          "flow": {
            "flow_id": "seq.effect.place_clue",
            "env": {
              "amount": 1,
              "from": "controller",
              "to": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          }
        },
        {
          "if": {
            "pred": {
              "created_eq": {
                "step": "prev",
                "n": 0
              }
            },
            "then": {
              "seq": [
                {
                  "flow": {
                    "flow_id": "seq.effect.ready",
                    "env": {
                      "card": "self"
                    }
                  }
                },
                {
                  "flow": {
                    "flow_id": "seq.engage",
                    "env": {
                      "mode": "effect",
                      "enemy": "self",
                      "investigator": "controller"
                    }
                  }
                },
                {
                  "flow": {
                    "flow_id": "seq.enemy.attack",
                    "env": {
                      "enemy": "self",
                      "target": "controller"
                    }
                  }
                }
              ]
            },
            "else": {
              "pass": null
            }
          }
        }
      ]
    }
  ]
}"#;

/// 12178 Herald of Flame — after this enemy attacks: heal 1 from each enemy here.
pub const HERALD_OF_FLAME_12178_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.enemy.attack",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.heal",
        "env": {
          "kind": "damage",
          "amount": 1,
          "target": {
            "each_in": {
              "matching": {
                "entity": "enemy",
                "at": {
                  "location_of": {
                    "ref": "source"
                  }
                }
              }
            }
          }
        }
      }
    }
  ]
}"#;

/// 12137 Mark of Elokoss — threat revelation + action discard (turn-end Forced = gap).
pub const MARK_OF_ELOKOSS_12137_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.zone.move",
        "env": {
          "card": "self",
          "to": {
            "threat_area_of": {
              "ref": "controller"
            }
          }
        }
      }
    }
  ]
}"#;

pub const MARK_OF_ELOKOSS_12137_ACTION_JSON: &str = r#"{
  "ability_id": "action:2",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": "self"
        }
      }
    }
  ]
}"#;

/// 12005 Detective's Intuition — play: gain 2 resources + heal 1 damage **or** horror.
///
/// Draw-from-deck reaction companion is a separate unit (not this JSON).
pub const DETECTIVES_INTUITION_12005_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "seq": [
        {
          "flow": {
            "flow_id": "seq.effect.gain_resource",
            "env": {
              "amount": 2,
              "investigator": "controller"
            }
          }
        },
        {
          "ask": {
            "ask_id": "12005:heal",
            "kind": "choose_branch",
            "bind_key": "heal_choice",
            "cont": {
              "if": {
                "pred": {
                  "eq": [
                    {
                      "memory": {
                        "key": "heal_choice"
                      }
                    },
                    {
                      "lit": "damage"
                    }
                  ]
                },
                "then": {
                  "flow": {
                    "flow_id": "seq.effect.heal",
                    "env": {
                      "kind": "damage",
                      "amount": 1,
                      "investigator": "controller"
                    }
                  }
                },
                "else": {
                  "flow": {
                    "flow_id": "seq.effect.heal",
                    "env": {
                      "kind": "horror",
                      "amount": 1,
                      "investigator": "controller"
                    }
                  }
                }
              }
            },
            "candidates": {
              "options": [
                "damage",
                "horror"
              ]
            }
          }
        }
      ]
    }
  ]
}"#;

/// 12147 Uptown — action: heal up to 2 damage among investigators/Allies here.
pub const UPTOWN_12147_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": {
    "once_per": "game"
  },
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "12147:heal_distribute",
        "kind": "assign_amount",
        "bind_key": "heal_shares",
        "cont": {
          "flow": {
            "flow_id": "seq.effect.heal",
            "env": {
              "kind": "damage",
              "amount_plan": "memory:heal_shares",
              "max_total": 2
            }
          }
        },
        "candidates": {
          "any_of": [
            {
              "entity": "investigator",
              "at": {
                "location_of": {
                  "ref": "source"
                }
              }
            },
            {
              "entity": "card",
              "card_types": [
                "asset"
              ],
              "traits": [
                "Ally"
              ],
              "at": {
                "location_of": {
                  "ref": "source"
                }
              }
            }
          ]
        }
      }
    }
  ]
}"#;

/// 12149 Northside — action spend 5 resources: discover 1 at any revealed Arkham location.
pub const NORTHSIDE_12149_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": {
    "once_per": "round"
  },
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_resources",
        "env": {
          "amount": 5,
          "investigator": "triggerer"
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "12149:discover_arkham",
        "kind": "target_entity",
        "bind_key": "picked_location",
        "cont": {
          "flow": {
            "flow_id": "seq.effect.discover_clue",
            "env": {
              "amount": 1,
              "investigator": "triggerer",
              "location": "memory:picked_location"
            }
          }
        },
        "candidates": {
          "filter": {
            "entity": "location",
            "revealed": true,
            "traits": [
              "Arkham"
            ]
          }
        }
      }
    }
  ]
}"#;

/// === NotZ B10 — composable Cond volume ===

/// 12146 Downtown — reaction after discover here → heal 1 horror (Ask target).
pub const DOWNTOWN_12146_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.effect.discover_clue",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "step": "location"
      },
      {
        "location_of": {
          "ref": "source"
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "12146:heal_horror",
        "kind": "target_entity",
        "bind_key": "heal_target",
        "cont": {
          "flow": {
            "flow_id": "seq.effect.heal",
            "env": {
              "kind": "horror",
              "amount": 1,
              "target": "memory:heal_target"
            }
          }
        },
        "candidates": {
          "any_of": [
            {
              "entity": "investigator",
              "at": {
                "location_of": {
                  "ref": "source"
                }
              }
            },
            {
              "entity": "card",
              "card_types": [
                "asset"
              ],
              "traits": [
                "Ally"
              ],
              "at": {
                "location_of": {
                  "ref": "source"
                }
              }
            }
          ]
        }
      }
    }
  ]
}"#;

/// 12161 Red Herring — intellect test; +2 difficulty if controller clues ≥ 2; fail → horror + place clue.
pub const RED_HERRING_12161_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
          "cmp": {
            "left": {
              "char": {
                "of": {
                  "ref": "controller"
                },
                "name": "clues"
              }
            },
            "op": "ge",
            "right": {
              "lit": 2
            }
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "intellect",
              "difficulty": 4
            },
            "inserts": [
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": false
                      },
                      "then": {
                        "seq": [
                          {
                            "flow": {
                              "flow_id": "seq.effect.deal",
                              "env": {
                                "kind": "horror",
                                "amount": 1,
                                "target": "controller"
                              }
                            }
                          },
                          {
                            "flow": {
                              "flow_id": "seq.effect.place_clue",
                              "env": {
                                "amount": 1,
                                "from": "controller",
                                "to": {
                                  "location_of": {
                                    "ref": "controller"
                                  }
                                }
                              }
                            }
                          }
                        ]
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            ]
          }
        },
        "else": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "intellect",
              "difficulty": 2
            },
            "inserts": [
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": false
                      },
                      "then": {
                        "seq": [
                          {
                            "flow": {
                              "flow_id": "seq.effect.deal",
                              "env": {
                                "kind": "horror",
                                "amount": 1,
                                "target": "controller"
                              }
                            }
                          },
                          {
                            "flow": {
                              "flow_id": "seq.effect.place_clue",
                              "env": {
                                "amount": 1,
                                "from": "controller",
                                "to": {
                                  "location_of": {
                                    "ref": "controller"
                                  }
                                }
                              }
                            }
                          }
                        ]
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            ]
          }
        }
      }
    }
  ]
}"#;

pub const RED_HERRING_12161_ST7_ON_FAIL_JSON: &str = r#"[
  {
    "seq": [
      {
        "flow": {
          "flow_id": "seq.effect.deal",
          "env": {
            "kind": "horror",
            "amount": 1,
            "target": "controller"
          }
        }
      },
      {
        "flow": {
          "flow_id": "seq.effect.place_clue",
          "env": {
            "amount": 1,
            "from": "controller",
            "to": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        }
      }
    ]
  }
]"#;

/// 12176 Ashen Rebirth — willpower (4); fail → must take 2 direct damage or 2 direct horror.
pub const ASHEN_REBIRTH_12176_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "difficulty": 4
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "ask": {
                      "ask_id": "12176:fail",
                      "kind": "choose_branch",
                      "bind_key": "fail_choice",
                      "cont": {
                        "if": {
                          "pred": {
                            "eq": [
                              {
                                "memory": {
                                  "key": "fail_choice"
                                }
                              },
                              {
                                "lit": "damage"
                              }
                            ]
                          },
                          "then": {
                            "flow": {
                              "flow_id": "seq.effect.deal",
                              "env": {
                                "kind": "damage",
                                "amount": 2,
                                "direct": "true",
                                "target": "controller"
                              }
                            }
                          },
                          "else": {
                            "flow": {
                              "flow_id": "seq.effect.deal",
                              "env": {
                                "kind": "horror",
                                "amount": 2,
                                "target": "controller",
                                "direct": "true"
                              }
                            }
                          }
                        }
                      },
                      "candidates": {
                        "options": [
                          "damage",
                          "horror"
                        ]
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

pub const ASHEN_REBIRTH_12176_ST7_ON_FAIL_JSON: &str = r#"[
  {
    "ask": {
      "ask_id": "12176:fail",
      "kind": "choose_branch",
      "bind_key": "fail_choice",
      "cont": {
        "if": {
          "pred": {
            "eq": [
              {
                "memory": {
                  "key": "fail_choice"
                }
              },
              {
                "lit": "damage"
              }
            ]
          },
          "then": {
            "flow": {
              "flow_id": "seq.effect.deal",
              "env": {
                "kind": "damage",
                "amount": 2,
                "direct": "true",
                "target": "controller"
              }
            }
          },
          "else": {
            "flow": {
              "flow_id": "seq.effect.deal",
              "env": {
                "kind": "horror",
                "amount": 2,
                "target": "controller",
                "direct": "true"
              }
            }
          }
        }
      },
      "candidates": {
        "options": [
          "damage",
          "horror"
        ]
      }
    }
  }
]"#;

/// 12066 Will of the Cosmos — place doom on controlled player card → discover here + elsewhere.
pub const WILL_OF_THE_COSMOS_12066_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "seq": [
        {
          "ask": {
            "ask_id": "12066:doom_card",
            "kind": "target_entity",
            "bind_key": "picked_card",
            "cont": {
              "flow": {
                "flow_id": "seq.effect.place_doom",
                "env": {
                  "amount": 1,
                  "target": "memory:picked_card"
                }
              }
            },
            "candidates": {
              "filter": {
                "entity": "card",
                "zones": [
                  "play"
                ],
                "owned_by": {
                  "ref": "controller"
                }
              }
            }
          }
        },
        {
          "flow": {
            "flow_id": "seq.effect.discover_clue",
            "env": {
              "amount": 1,
              "investigator": "controller",
              "location": {
                "location_of": {
                  "ref": "controller"
                }
              }
            }
          }
        },
        {
          "ask": {
            "ask_id": "12066:other_location",
            "kind": "target_entity",
            "bind_key": "picked_location",
            "cont": {
              "flow": {
                "flow_id": "seq.effect.discover_clue",
                "env": {
                  "amount": 1,
                  "investigator": "controller",
                  "location": "memory:picked_location"
                }
              }
            },
            "candidates": {
              "filter": {
                "entity": "location",
                "revealed": true,
                "other_than": {
                  "location_of": {
                    "ref": "controller"
                  }
                }
              }
            }
          }
        }
      ]
    }
  ]
}"#;

/// 12086 Broken Bottle — Fight +1 combat; on success may discard self for +1 damage.
pub const BROKEN_BOTTLE_12086_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "combat",
          "skill_modifier": 1,
          "investigator": "controller"
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "ask": {
                      "ask_id": "12086:discard_bonus",
                      "kind": "choose_branch",
                      "bind_key": "bonus_choice",
                      "cont": {
                        "if": {
                          "pred": {
                            "eq": [
                              {
                                "memory": {
                                  "key": "bonus_choice"
                                }
                              },
                              {
                                "lit": "discard"
                              }
                            ]
                          },
                          "then": {
                            "seq": [
                              {
                                "flow": {
                                  "flow_id": "seq.effect.discard_card",
                                  "env": {
                                    "card": "self"
                                  }
                                }
                              },
                              {
                                "flow": {
                                  "flow_id": "seq.effect.deal",
                                  "env": {
                                    "kind": "damage",
                                    "amount": 1,
                                    "target": "skill_test_target"
                                  }
                                }
                              }
                            ]
                          },
                          "else": {
                            "pass": null
                          }
                        }
                      },
                      "candidates": {
                        "options": [
                          "discard",
                          "keep"
                        ]
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

pub const BROKEN_BOTTLE_12086_ST7_ON_SUCCESS_JSON: &str = r#"[
  {
    "ask": {
      "ask_id": "12086:discard_bonus",
      "kind": "choose_branch",
      "bind_key": "bonus_choice",
      "cont": {
        "if": {
          "pred": {
            "eq": [
              {
                "memory": {
                  "key": "bonus_choice"
                }
              },
              {
                "lit": "discard"
              }
            ]
          },
          "then": {
            "seq": [
              {
                "flow": {
                  "flow_id": "seq.effect.discard_card",
                  "env": {
                    "card": "self"
                  }
                }
              },
              {
                "flow": {
                  "flow_id": "seq.effect.deal",
                  "env": {
                    "kind": "damage",
                    "amount": 1,
                    "target": "skill_test_target"
                  }
                }
              }
            ]
          },
          "else": {
            "pass": null
          }
        }
      },
      "candidates": {
        "options": [
          "discard",
          "keep"
        ]
      }
    }
  }
]"#;

/// 12153 Southside — `[action][action]` assign 3 draws among investigators here.
///
/// Printed N=2 actions = Activate channel FoldCost → `costs: []`.
/// Group limit → personal `once_per: round` (same interim as 12116).
pub const SOUTHSIDE_12153_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": {
    "once_per": "round"
  },
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "12153:draw_distribute",
        "kind": "assign_amount",
        "bind_key": "draw_shares",
        "cont": {
          "flow": {
            "flow_id": "seq.draw.investigator",
            "env": {
              "amount_plan": "memory:draw_shares",
              "max_total": 3
            }
          }
        },
        "candidates": {
          "filter": {
            "entity": "investigator",
            "at": {
              "location_of": {
                "ref": "source"
              }
            }
          }
        }
      }
    }
  ]
}"#;

/// 12058 Cloak of Resonance — when horror placed on self, exhaust → damage an enemy here.
pub const CLOAK_OF_RESONANCE_12058_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.effect.deal",
    "slot": "simultaneous", "timing_word": "when"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "target"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "cmp": {
          "left": {
            "step": "horror"
          },
          "op": "gt",
          "right": {
            "lit": 0
          }
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "12058:enemy",
        "kind": "target_entity",
        "bind_key": "picked_enemy",
        "cont": {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "damage",
              "amount": 1,
              "target": "memory:picked_enemy"
            }
          }
        },
        "candidates": {
          "filter": {
            "entity": "enemy",
            "at": {
              "location_of": {
                "ref": "source"
              }
            }
          }
        }
      }
    }
  ]
}"#;

/// 12177 Queen's Knight — Forced when this enemy takes damage → deal 1 damage to Elokoss.
///
/// Hunter = keyword mount.
pub const QUEENS_KNIGHT_12177_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.deal",
    "slot": "simultaneous", "timing_word": "when"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "cmp": {
          "left": {
            "step": "damage"
          },
          "op": "gt",
          "right": {
            "lit": 0
          }
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "damage",
          "amount": 1,
          "target": "elokoss"
        }
      }
    }
  ]
}"#;

/// === NotZ B11 — composable Cond volume ===

/// 12098 The Gold Bug — revelation → threat area; action → shuffle into deck.
///
/// Constant "-1 health and -1 sanity" is a separate Grant (not this IR).
pub const GOLD_BUG_12098_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.zone.move",
        "env": {
          "card": "self",
          "to": {
            "threat_area_of": {
              "ref": "controller"
            }
          }
        }
      }
    }
  ]
}"#;

pub const GOLD_BUG_12098_ACTION_JSON: &str = r#"{
  "ability_id": "action:1",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.zone.move",
        "env": {
          "card": "self",
          "to": "controller_deck",
          "shuffle": "true"
        }
      }
    }
  ]
}"#;

/// 12131 Mutated! — willpower (2); +2 difficulty if enemy at your location; fail → Ask.
pub const MUTATED_12131_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
          "cmp": {
            "left": {
              "count": {
                "set": {
                  "matching": {
                    "entity": "enemy",
                    "at": {
                      "location_of": {
                        "ref": "controller"
                      }
                    }
                  }
                }
              }
            },
            "op": "ge",
            "right": {
              "lit": 1
            }
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "willpower",
              "difficulty": 4
            },
            "inserts": [
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": false
                      },
                      "then": {
                        "ask": {
                          "ask_id": "12131:fail",
                          "kind": "choose_branch",
                          "bind_key": "fail_choice",
                          "cont": {
                            "if": {
                              "pred": {
                                "eq": [
                                  {
                                    "memory": {
                                      "key": "fail_choice"
                                    }
                                  },
                                  {
                                    "lit": "self_damage_2"
                                  }
                                ]
                              },
                              "then": {
                                "flow": {
                                  "flow_id": "seq.effect.deal",
                                  "env": {
                                    "kind": "damage",
                                    "amount": 2,
                                    "target": "controller"
                                  }
                                }
                              },
                              "else": {
                                "flow": {
                                  "flow_id": "seq.effect.deal",
                                  "env": {
                                    "kind": "horror",
                                    "amount": 1,
                                    "target": {
                                      "each_in": {
                                        "matching": {
                                          "entity": "investigator",
                                          "at": {
                                            "location_of": {
                                              "ref": "controller"
                                            }
                                          }
                                        }
                                      }
                                    }
                                  }
                                }
                              }
                            }
                          },
                          "candidates": {
                            "options": [
                              "self_damage_2",
                              "each_horror_1"
                            ]
                          }
                        }
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            ]
          }
        },
        "else": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "willpower",
              "difficulty": 2
            },
            "inserts": [
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": false
                      },
                      "then": {
                        "ask": {
                          "ask_id": "12131:fail",
                          "kind": "choose_branch",
                          "bind_key": "fail_choice",
                          "cont": {
                            "if": {
                              "pred": {
                                "eq": [
                                  {
                                    "memory": {
                                      "key": "fail_choice"
                                    }
                                  },
                                  {
                                    "lit": "self_damage_2"
                                  }
                                ]
                              },
                              "then": {
                                "flow": {
                                  "flow_id": "seq.effect.deal",
                                  "env": {
                                    "kind": "damage",
                                    "amount": 2,
                                    "target": "controller"
                                  }
                                }
                              },
                              "else": {
                                "flow": {
                                  "flow_id": "seq.effect.deal",
                                  "env": {
                                    "kind": "horror",
                                    "amount": 1,
                                    "target": {
                                      "each_in": {
                                        "matching": {
                                          "entity": "investigator",
                                          "at": {
                                            "location_of": {
                                              "ref": "controller"
                                            }
                                          }
                                        }
                                      }
                                    }
                                  }
                                }
                              }
                            }
                          },
                          "candidates": {
                            "options": [
                              "self_damage_2",
                              "each_horror_1"
                            ]
                          }
                        }
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            ]
          }
        }
      }
    }
  ]
}"#;

pub const MUTATED_12131_ST7_ON_FAIL_JSON: &str = r#"[
  {
    "ask": {
      "ask_id": "12131:fail",
      "kind": "choose_branch",
      "bind_key": "fail_choice",
      "cont": {
        "if": {
          "pred": {
            "eq": [
              {
                "memory": {
                  "key": "fail_choice"
                }
              },
              {
                "lit": "self_damage_2"
              }
            ]
          },
          "then": {
            "flow": {
              "flow_id": "seq.effect.deal",
              "env": {
                "kind": "damage",
                "amount": 2,
                "target": "controller"
              }
            }
          },
          "else": {
            "flow": {
              "flow_id": "seq.effect.deal",
              "env": {
                "kind": "horror",
                "amount": 1,
                "target": {
                  "each_in": {
                    "matching": {
                      "entity": "investigator",
                      "at": {
                        "location_of": {
                          "ref": "controller"
                        }
                      }
                    }
                  }
                }
              }
            }
          }
        }
      },
      "candidates": {
        "options": [
          "self_damage_2",
          "each_horror_1"
        ]
      }
    }
  }
]"#;

/// 12079 "Shove off!" — Evade; on success deal 1 damage to evaded enemy.
///
/// Fail → return to hand at end of turn is a turn-end hook gap (deferred).
pub const SHOVE_OFF_12079_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "agility",
          "investigator": "controller"
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.deal",
                      "env": {
                        "kind": "damage",
                        "amount": 1,
                        "target": "skill_test_target"
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

pub const SHOVE_OFF_12079_ST7_ON_SUCCESS_JSON: &str = r#"[
  {
    "flow": {
      "flow_id": "seq.effect.deal",
      "env": {
        "kind": "damage",
        "amount": 1,
        "target": "skill_test_target"
      }
    }
  }
]"#;

/// 12088 Hand-Crank Flashlight — Investigate +1; on success may discard for -1 shroud Register.
pub const HAND_CRANK_FLASHLIGHT_12088_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "intellect",
          "skill_modifier": 1,
          "investigator": "controller"
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "ask": {
                      "ask_id": "12088:discard_shroud",
                      "kind": "choose_branch",
                      "bind_key": "bonus_choice",
                      "cont": {
                        "if": {
                          "pred": {
                            "eq": [
                              {
                                "memory": {
                                  "key": "bonus_choice"
                                }
                              },
                              {
                                "lit": "discard"
                              }
                            ]
                          },
                          "then": {
                            "seq": [
                              {
                                "flow": {
                                  "flow_id": "seq.effect.discard_card",
                                  "env": {
                                    "card": "self"
                                  }
                                }
                              },
                              {
                                "flow": {
                                  "flow_id": "seq.effect.register",
                                  "env": {
                                    "template": "location_shroud_minus_1_until_end_of_round",
                                    "bearer": {
                                      "location_of": {
                                        "ref": "controller"
                                      }
                                    }
                                  }
                                }
                              }
                            ]
                          },
                          "else": {
                            "pass": null
                          }
                        }
                      },
                      "candidates": {
                        "options": [
                          "discard",
                          "keep"
                        ]
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

pub const HAND_CRANK_FLASHLIGHT_12088_ST7_ON_SUCCESS_JSON: &str = r#"[
  {
    "ask": {
      "ask_id": "12088:discard_shroud",
      "kind": "choose_branch",
      "bind_key": "bonus_choice",
      "cont": {
        "if": {
          "pred": {
            "eq": [
              {
                "memory": {
                  "key": "bonus_choice"
                }
              },
              {
                "lit": "discard"
              }
            ]
          },
          "then": {
            "seq": [
              {
                "flow": {
                  "flow_id": "seq.effect.discard_card",
                  "env": {
                    "card": "self"
                  }
                }
              },
              {
                "flow": {
                  "flow_id": "seq.effect.register",
                  "env": {
                    "template": "location_shroud_minus_1_until_end_of_round",
                    "bearer": {
                      "location_of": {
                        "ref": "controller"
                      }
                    }
                  }
                }
              }
            ]
          },
          "else": {
            "pass": null
          }
        }
      },
      "candidates": {
        "options": [
          "discard",
          "keep"
        ]
      }
    }
  }
]"#;

/// 12194 Dissonance — willpower (3); fail → lose action + choose cardtype → discard matching hand.
pub const DISSONANCE_12194_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "difficulty": 3
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "seq": [
                      {
                        "flow": {
                          "flow_id": "seq.effect.lose_action",
                          "env": {
                            "amount": 1,
                            "investigator": "controller"
                          }
                        }
                      },
                      {
                        "ask": {
                          "ask_id": "12194:cardtype",
                          "kind": "choose_branch",
                          "bind_key": "named_cardtype",
                          "cont": {
                            "flow": {
                              "flow_id": "seq.effect.discard_card",
                              "env": {
                                "mode": "all_matching",
                                "zone": "hand",
                                "investigator": "controller",
                                "cardtype": "memory:named_cardtype",
                                "exclude_weakness": "true"
                              }
                            }
                          },
                          "candidates": {
                            "options": [
                              "asset",
                              "event",
                              "skill"
                            ]
                          }
                        }
                      }
                    ]
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

pub const DISSONANCE_12194_ST7_ON_FAIL_JSON: &str = r#"[
  {
    "seq": [
      {
        "flow": {
          "flow_id": "seq.effect.lose_action",
          "env": {
            "amount": 1,
            "investigator": "controller"
          }
        }
      },
      {
        "ask": {
          "ask_id": "12194:cardtype",
          "kind": "choose_branch",
          "bind_key": "named_cardtype",
          "cont": {
            "flow": {
              "flow_id": "seq.effect.discard_card",
              "env": {
                "mode": "all_matching",
                "zone": "hand",
                "investigator": "controller",
                "cardtype": "memory:named_cardtype",
                "exclude_weakness": "true"
              }
            }
          },
          "candidates": {
            "options": [
              "asset",
              "event",
              "skill"
            ]
          }
        }
      }
    ]
  }
]"#;

/// 12195 Torment — Peril; willpower (3); fail → name cardtype → each investigator discards 1.
pub const TORMENT_12195_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "difficulty": 3
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "ask": {
                      "ask_id": "12195:cardtype",
                      "kind": "choose_branch",
                      "bind_key": "named_cardtype",
                      "cont": {
                        "flow": {
                          "flow_id": "seq.effect.discard_card",
                          "env": {
                            "mode": "one_matching_each",
                            "zone": "hand",
                            "investigator": "each_investigator",
                            "cardtype": "memory:named_cardtype"
                          }
                        }
                      },
                      "candidates": {
                        "options": [
                          "asset",
                          "event",
                          "skill"
                        ]
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

pub const TORMENT_12195_ST7_ON_FAIL_JSON: &str = r#"[
  {
    "ask": {
      "ask_id": "12195:cardtype",
      "kind": "choose_branch",
      "bind_key": "named_cardtype",
      "cont": {
        "flow": {
          "flow_id": "seq.effect.discard_card",
          "env": {
            "mode": "one_matching_each",
            "zone": "hand",
            "investigator": "each_investigator",
            "cardtype": "memory:named_cardtype"
          }
        }
      },
      "candidates": {
        "options": [
          "asset",
          "event",
          "skill"
        ]
      }
    }
  }
]"#;

/// 12179b Elokoss — after evade this enemy: Ready her.
///
/// Hunter / Massive / Retaliate / +5 health = keyword / printed-stat mounts.
/// "cannot attack you for the remainder of the round" → Register RESTRICTION (deferred detail).
pub const ELOKOSS_12179B_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.evade",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "seq": [
        {
          "flow": {
            "flow_id": "seq.effect.ready",
            "env": {
              "card": "self"
            }
          }
        },
        {
          "flow": {
            "flow_id": "seq.effect.register",
            "env": {
              "template": "cannot_attack_evader_until_end_of_round",
              "bearer": "self",
              "against": "performing"
            }
          }
        }
      ]
    }
  ]
}"#;

/// === NotZ B12 — composable Cond volume ===

/// 12026 Counterattack — Fast play WOULD enemy attack at your location: Cancel + 1 damage.
pub const COUNTERATTACK_12026_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.enemy.attack",
    "slot": "simultaneous", "timing_word": "would"
  },
  "condition": {
    "eq": [
      {
        "location_of": {
          "step": "target"
        }
      },
      {
        "location_of": {
          "ref": "controller"
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "seq": [
        {
          "flow": {
            "flow_id": "seq.interrupt.cancel",
            "env": {
              "target_kind": "sequence",
              "sequence": "current"
            }
          }
        },
        {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "damage",
              "amount": 1,
              "target": {
                "step": "subject"
              }
            }
          }
        }
      ]
    }
  ]
}"#;

/// 12028 Sledgehammer — Fight +1 damage (1 action).
pub const SLEDGEHAMMER_12028_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.action.fight",
        "env": {
          "skill": "combat",
          "damage_bonus": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// 12028 Sledgehammer — `[action][action]` Fight +3 combat; may exhaust for +2 damage.
///
/// Printed N=2 actions = Activate channel FoldCost → `costs: []` (not perform).
pub const SLEDGEHAMMER_12028_ACTION_HEAVY_JSON: &str = r#"{
  "ability_id": "action:1",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "combat",
          "skill_modifier": 3,
          "investigator": "controller"
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "ask": {
                      "ask_id": "12028:exhaust_bonus",
                      "kind": "choose_branch",
                      "bind_key": "bonus_choice",
                      "cont": {
                        "if": {
                          "pred": {
                            "eq": [
                              {
                                "memory": {
                                  "key": "bonus_choice"
                                }
                              },
                              {
                                "lit": "exhaust"
                              }
                            ]
                          },
                          "then": {
                            "seq": [
                              {
                                "flow": {
                                  "flow_id": "seq.effect.exhaust",
                                  "env": {
                                    "card": "self"
                                  }
                                }
                              },
                              {
                                "flow": {
                                  "flow_id": "seq.effect.deal",
                                  "env": {
                                    "kind": "damage",
                                    "amount": 2,
                                    "target": "skill_test_target"
                                  }
                                }
                              }
                            ]
                          },
                          "else": {
                            "pass": null
                          }
                        }
                      },
                      "candidates": {
                        "options": [
                          "exhaust",
                          "keep"
                        ]
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

pub const SLEDGEHAMMER_12028_ST7_ON_SUCCESS_JSON: &str = r#"[
  {
    "ask": {
      "ask_id": "12028:exhaust_bonus",
      "kind": "choose_branch",
      "bind_key": "bonus_choice",
      "cont": {
        "if": {
          "pred": {
            "eq": [
              {
                "memory": {
                  "key": "bonus_choice"
                }
              },
              {
                "lit": "exhaust"
              }
            ]
          },
          "then": {
            "seq": [
              {
                "flow": {
                  "flow_id": "seq.effect.exhaust",
                  "env": {
                    "card": "self"
                  }
                }
              },
              {
                "flow": {
                  "flow_id": "seq.effect.deal",
                  "env": {
                    "kind": "damage",
                    "amount": 2,
                    "target": "skill_test_target"
                  }
                }
              }
            ]
          },
          "else": {
            "pass": null
          }
        }
      },
      "candidates": {
        "options": [
          "exhaust",
          "keep"
        ]
      }
    }
  }
]"#;

/// 12055 Decisive Strike — Fight +2 combat / +1 damage; if defeats, gain 5 resources.
///
/// ST.7 on_success gain is gated by fight-result defeat (runtime: defeated_this_attack).
pub const DECISIVE_STRIKE_12055_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "combat",
          "skill_modifier": 2,
          "damage_bonus": 1,
          "investigator": "controller"
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "flow": {
                      "flow_id": "seq.effect.gain_resource",
                      "env": {
                        "amount": 5,
                        "investigator": "controller",
                        "gate": "defeated_this_attack"
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

pub const DECISIVE_STRIKE_12055_ST7_ON_SUCCESS_JSON: &str = r#"[
  {
    "flow": {
      "flow_id": "seq.effect.gain_resource",
      "env": {
        "amount": 5,
        "investigator": "controller",
        "gate": "defeated_this_attack"
      }
    }
  }
]"#;

/// 12075 Jumpsuit — Fast: discard self → Tool/Weapon from discard to hand.
pub const JUMPSUIT_12075_FREE_JSON: &str = r#"{
  "ability_id": "free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "seq": [
        {
          "flow": {
            "flow_id": "seq.effect.discard_card",
            "env": {
              "card": "self"
            }
          }
        },
        {
          "ask": {
            "ask_id": "12075:from_discard",
            "kind": "target_entity",
            "bind_key": "picked_card",
            "cont": {
              "flow": {
                "flow_id": "seq.zone.move",
                "env": {
                  "card": "memory:picked_card",
                  "to": "controller_hand"
                }
              }
            },
            "candidates": {
              "filter": {
                "entity": "card",
                "zones": [
                  "discard"
                ],
                "traits": {
                  "any": [
                    "Tool",
                    "Weapon"
                  ]
                },
                "owned_by": {
                  "ref": "controller"
                }
              }
            }
          }
        }
      ]
    }
  ]
}"#;

/// 12154 French Hill — discard 1 from hand: place 1 charge or secret on controlled asset.
pub const FRENCH_HILL_12154_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": {
    "once_per": "round"
  },
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "12154:discard",
        "kind": "discard_select",
        "bind_key": "discarded_card",
        "cont": {
          "seq": [
            {
              "flow": {
                "flow_id": "seq.effect.discard_card",
                "env": {
                  "card": "memory:discarded_card"
                }
              }
            },
            {
              "ask": {
                "ask_id": "12154:token_kind",
                "kind": "choose_branch",
                "bind_key": "token_kind",
                "cont": {
                  "ask": {
                    "ask_id": "12154:asset",
                    "kind": "target_entity",
                    "bind_key": "picked_asset",
                    "cont": {
                      "flow": {
                        "flow_id": "seq.effect.place_token",
                        "env": {
                          "token": "memory:token_kind",
                          "amount": 1,
                          "target": "memory:picked_asset"
                        }
                      }
                    },
                    "candidates": {
                      "filter": {
                        "entity": "card",
                        "card_types": [
                          "asset"
                        ],
                        "zones": [
                          "play"
                        ],
                        "owned_by": {
                          "ref": "controller"
                        }
                      }
                    }
                  }
                },
                "candidates": {
                  "options": [
                    "charge",
                    "secret"
                  ]
                }
              }
            }
          ]
        },
        "candidates": {
          "filter": {
            "entity": "card",
            "zones": [
              "hand"
            ],
            "owned_by": {
              "ref": "controller"
            }
          }
        }
      }
    }
  ]
}"#;

/// 12182 Sewer Culvert — Resign action.
///
/// Connectivity to Sewer Tunnels is location topology (not AbilitySpec).
pub const SEWER_CULVERT_12182_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.resign",
        "env": {
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// 12163 Aerial Pursuit — Surge; nearest non-Elite enemy moves toward you, then may attack.
pub const AERIAL_PURSUIT_12163_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "seq": [
        {
          "flow": {
            "flow_id": "seq.effect.register",
            "env": {
              "template": "keyword_surge",
              "bearer": "self"
            }
          }
        },
        {
          "flow": {
            "flow_id": "seq.effect.move",
            "env": {
              "subject": "nearest_non_elite_enemy",
              "toward": {
                "location_of": {
                  "ref": "controller"
                }
              },
              "steps": 1,
              "move_kind": "move"
            }
          }
        },
        {
          "flow": {
            "flow_id": "seq.enemy.attack",
            "env": {
              "subject": "moved_enemy",
              "mode": "if_engaged"
            }
          }
        }
      ]
    }
  ]
}"#;

/// === NotZ B13 — composable Cond volume ===

/// 12045 M1903 Hammerless — spend ammo: Fight (agility); +1 damage if target exhausted.
///
/// Uses(4 ammo) is definition uses. Exhausted bonus gated at fight-kernel (`gate`).
pub const M1903_12045_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_token",
        "env": {
          "token": "ammo",
          "amount": 1,
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.action.fight",
        "env": {
          "skill": "agility",
          "damage_bonus": 1,
          "damage_bonus_gate": "target_exhausted",
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// 12135 Emergent Evils — Resign; each investigator resigns.
pub const EMERGENT_EVILS_12135_ACTION_JSON: &str = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.resign",
        "env": {
          "investigator": "each_investigator"
        }
      }
    }
  ]
}"#;

/// 12127 Extraplanar Visions — test willpower or intellect (X=hand size); fail → damage + random discard.
pub const EXTRAPLANAR_VISIONS_12127_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "12127:skill",
        "kind": "choose_branch",
        "bind_key": "picked_skill",
        "cont": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "memory:picked_skill",
              "difficulty_source": {
                "count": {
                  "set": {
                    "cards_in_hand_of": {
                      "ref": "controller"
                    }
                  }
                }
              }
            },
            "inserts": [
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": false
                      },
                      "then": {
                        "seq": [
                          {
                            "flow": {
                              "flow_id": "seq.effect.deal",
                              "env": {
                                "kind": "damage",
                                "amount": 1,
                                "target": "controller"
                              }
                            }
                          },
                          {
                            "flow": {
                              "flow_id": "seq.effect.discard_card",
                              "env": {
                                "mode": "random",
                                "zone": "hand",
                                "amount": 1,
                                "investigator": "controller"
                              }
                            }
                          }
                        ]
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            ]
          }
        },
        "candidates": {
          "options": [
            "willpower",
            "intellect"
          ]
        }
      }
    }
  ]
}"#;

pub const EXTRAPLANAR_VISIONS_12127_ST7_ON_FAIL_JSON: &str = r#"[
  {
    "seq": [
      {
        "flow": {
          "flow_id": "seq.effect.deal",
          "env": {
            "kind": "damage",
            "amount": 1,
            "target": "controller"
          }
        }
      },
      {
        "flow": {
          "flow_id": "seq.effect.discard_card",
          "env": {
            "mode": "random",
            "zone": "hand",
            "amount": 1,
            "investigator": "controller"
          }
        }
      }
    ]
  }
]"#;

/// 12074 Hunter's Instinct — after engage: spend supply + exhaust → event from discard to hand.
pub const HUNTERS_INSTINCT_12074_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.engage",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_token",
        "env": {
          "token": "supply",
          "amount": 1,
          "card": {
            "ref": "source"
          }
        }
      }
    },
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "12074:event",
        "kind": "target_entity",
        "bind_key": "picked_card",
        "cont": {
          "flow": {
            "flow_id": "seq.zone.move",
            "env": {
              "card": "memory:picked_card",
              "to": "controller_hand"
            }
          }
        },
        "candidates": {
          "filter": {
            "entity": "card",
            "card_types": [
              "event"
            ],
            "zones": [
              "discard"
            ],
            "max_level": 0,
            "owned_by": {
              "ref": "controller"
            }
          }
        }
      }
    }
  ]
}"#;

/// 12037 Through the Cracks — Evade; +1 agility per clue (max +3); may disengage+move on success.
pub const THROUGH_THE_CRACKS_12037_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "agility",
          "skill_modifier_per_clue": 1,
          "skill_modifier_max": 3,
          "investigator": "controller"
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "ask": {
                      "ask_id": "12037:flee",
                      "kind": "choose_branch",
                      "bind_key": "flee_choice",
                      "cont": {
                        "if": {
                          "pred": {
                            "eq": [
                              {
                                "memory": {
                                  "key": "flee_choice"
                                }
                              },
                              {
                                "lit": "flee"
                              }
                            ]
                          },
                          "then": {
                            "seq": [
                              {
                                "flow": {
                                  "flow_id": "seq.engage",
                                  "env": {
                                    "mode": "disengage_all",
                                    "investigator": "controller"
                                  }
                                }
                              },
                              {
                                "ask": {
                                  "ask_id": "12037:destination",
                                  "kind": "target_entity",
                                  "bind_key": "picked_location",
                                  "cont": {
                                    "flow": {
                                      "flow_id": "seq.effect.move",
                                      "env": {
                                        "move_kind": "move",
                                        "subject": "controller",
                                        "destination": "memory:picked_location"
                                      }
                                    }
                                  },
                                  "candidates": {
                                    "filter": {
                                      "entity": "location",
                                      "at": {
                                        "connecting_to": {
                                          "ref": "controller"
                                        }
                                      },
                                      "revealed": true
                                    }
                                  }
                                }
                              }
                            ]
                          },
                          "else": {
                            "pass": null
                          }
                        }
                      },
                      "candidates": {
                        "options": [
                          "flee",
                          "stay"
                        ]
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

pub const THROUGH_THE_CRACKS_12037_ST7_ON_SUCCESS_JSON: &str = r#"[
  {
    "ask": {
      "ask_id": "12037:flee",
      "kind": "choose_branch",
      "bind_key": "flee_choice",
      "cont": {
        "if": {
          "pred": {
            "eq": [
              {
                "memory": {
                  "key": "flee_choice"
                }
              },
              {
                "lit": "flee"
              }
            ]
          },
          "then": {
            "seq": [
              {
                "flow": {
                  "flow_id": "seq.engage",
                  "env": {
                    "mode": "disengage_all",
                    "investigator": "controller"
                  }
                }
              },
              {
                "ask": {
                  "ask_id": "12037:destination",
                  "kind": "target_entity",
                  "bind_key": "picked_location",
                  "cont": {
                    "flow": {
                      "flow_id": "seq.effect.move",
                      "env": {
                        "move_kind": "move",
                        "subject": "controller",
                        "destination": "memory:picked_location"
                      }
                    }
                  },
                  "candidates": {
                    "filter": {
                      "entity": "location",
                      "at": {
                        "connecting_to": {
                          "ref": "controller"
                        }
                      },
                      "revealed": true
                    }
                  }
                }
              }
            ]
          },
          "else": {
            "pass": null
          }
        }
      },
      "candidates": {
        "options": [
          "flee",
          "stay"
        ]
      }
    }
  }
]"#;

/// 12041 Through the Cracks — same tree; +2 agility per clue (max +6).
pub const THROUGH_THE_CRACKS_12041_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "agility",
          "skill_modifier_per_clue": 2,
          "skill_modifier_max": 6,
          "investigator": "controller"
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": true
                  },
                  "then": {
                    "ask": {
                      "ask_id": "12037:flee",
                      "kind": "choose_branch",
                      "bind_key": "flee_choice",
                      "cont": {
                        "if": {
                          "pred": {
                            "eq": [
                              {
                                "memory": {
                                  "key": "flee_choice"
                                }
                              },
                              {
                                "lit": "flee"
                              }
                            ]
                          },
                          "then": {
                            "seq": [
                              {
                                "flow": {
                                  "flow_id": "seq.engage",
                                  "env": {
                                    "mode": "disengage_all",
                                    "investigator": "controller"
                                  }
                                }
                              },
                              {
                                "ask": {
                                  "ask_id": "12037:destination",
                                  "kind": "target_entity",
                                  "bind_key": "picked_location",
                                  "cont": {
                                    "flow": {
                                      "flow_id": "seq.effect.move",
                                      "env": {
                                        "move_kind": "move",
                                        "subject": "controller",
                                        "destination": "memory:picked_location"
                                      }
                                    }
                                  },
                                  "candidates": {
                                    "filter": {
                                      "entity": "location",
                                      "at": {
                                        "connecting_to": {
                                          "ref": "controller"
                                        }
                                      },
                                      "revealed": true
                                    }
                                  }
                                }
                              }
                            ]
                          },
                          "else": {
                            "pass": null
                          }
                        }
                      },
                      "candidates": {
                        "options": [
                          "flee",
                          "stay"
                        ]
                      }
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

/// 12183 Sewer Tunnels — Forced after enter: discard encounter until enemy, then draw it.
pub const SEWER_TUNNELS_12183_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "step": "destination"
      },
      {
        "location_of": {
          "ref": "source"
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw.encounter",
        "env": {
          "mode": "discard_until_enemy_then_draw",
          "investigator": "performing"
        }
      }
    }
  ]
}"#;

/// 12157 Arcane Lock — attach to location; action test (4) to discard.
///
/// Additional action cost to enter/leave = Restriction Register (enter-play mount).
pub const ARCANE_LOCK_12157_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "seq": [
        {
          "flow": {
            "flow_id": "seq.zone.move",
            "env": {
              "card": "self",
              "to": {
                "location_of": {
                  "ref": "controller"
                }
              },
              "limit_one_per_location": "true"
            }
          }
        },
        {
          "flow": {
            "flow_id": "seq.effect.register",
            "env": {
              "template": "additional_action_cost_enter_leave_attached",
              "bearer": "self"
            }
          }
        }
      ]
    }
  ]
}"#;

pub const ARCANE_LOCK_12157_ACTION_JSON: &str = r#"{
  "ability_id": "action:1",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "12157:skill",
        "kind": "choose_branch",
        "bind_key": "picked_skill",
        "cont": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "memory:picked_skill",
              "difficulty": 4
            },
            "inserts": [
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": true
                      },
                      "then": {
                        "flow": {
                          "flow_id": "seq.effect.discard_card",
                          "env": {
                            "card": "self"
                          }
                        }
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            ]
          }
        },
        "candidates": {
          "options": [
            "willpower",
            "intellect"
          ]
        }
      }
    }
  ]
}"#;

pub const ARCANE_LOCK_12157_ST7_ON_SUCCESS_JSON: &str = r#"[
  {
    "flow": {
      "flow_id": "seq.effect.discard_card",
      "env": {
        "card": "self"
      }
    }
  }
]"#;

/// 12145 Downtown — reaction after discover here → gain 1 resource.
pub const DOWNTOWN_12145_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.effect.discover_clue",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "step": "location"
      },
      {
        "location_of": {
          "ref": "source"
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.gain_resource",
        "env": {
          "amount": 1,
          "investigator": "triggerer"
        }
      }
    }
  ]
}"#;

/// 12046 Olivier Bishop — Constant: You get +1 [agility].
pub const OLIVIER_BISHOP_12046_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "while_in_play",
          "stat": "skill_agility",
          "op": "add",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 12046 Olivier Bishop — free: exhaust → move to connecting location.
pub const OLIVIER_BISHOP_12046_FREE_JSON: &str = r#"{
  "ability_id": "free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "12046:move_connecting",
        "kind": "target_entity",
        "bind_key": "picked_location",
        "cont": {
          "flow": {
            "flow_id": "seq.effect.move",
            "env": {
              "move_kind": "move",
              "subject": "controller",
              "destination": "memory:picked_location"
            }
          }
        },
        "candidates": {
          "filter": {
            "entity": "location",
            "at": {
              "connecting_to": {
                "ref": "source"
              }
            }
          }
        }
      }
    }
  ]
}"#;

/// 12184 Sewer Tunnels — Forced after enter this location → lose 1 action.
pub const SEWER_TUNNELS_12184_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "step": "destination"
      },
      {
        "location_of": {
          "ref": "source"
        }
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.lose_action",
        "env": {
          "amount": 1,
          "investigator": {
            "step": "subject"
          }
        }
      }
    }
  ]
}"#;

/// 12188 Zealot — Forced after this enemy enters play → place 1 doom on it.
///
/// Aloof keyword = mount, not this AbilitySpec.
pub const ZEALOT_12188_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.zone.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "source"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "origin"
            }
          },
          {
            "lit": "out_of_play"
          }
        ]
      },
      {
        "eq": [
          {
            "zone_of": {
              "step": "destination"
            }
          },
          {
            "lit": "in_play"
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.place_doom",
        "env": {
          "amount": 1,
          "target": "self"
        }
      }
    }
  ]
}"#;

/// 12132 Mutated Experiment — Forced when defeated → each at its location take horror.
pub const MUTATED_EXPERIMENT_12132_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.enemy.defeat",
    "slot": "simultaneous",
    "timing_word": "when"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "horror",
          "amount": 1,
          "target": {
            "each_in": {
              "matching": {
                "entity": "investigator",
                "at": {
                  "location_of": {
                    "ref": "source"
                  }
                }
              }
            }
          }
        }
      }
    }
  ]
}"#;

/// 12164 Rogue Gangster — Forced after engages you → lose 1 resource or attack.
///
/// Hunter / Prey / Retaliate = keyword mounts, not this AbilitySpec.
pub const ROGUE_GANGSTER_12164_FORCED_JSON: &str = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.engage",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "step": "subject"
      },
      {
        "ref": "source"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "seq": [
        {
          "flow": {
            "flow_id": "seq.effect.lose_resources",
            "env": {
              "amount": 1,
              "investigator": "controller"
            }
          }
        },
        {
          "if": {
            "pred": {
              "created_eq": {
                "step": "prev",
                "n": 0
              }
            },
            "then": {
              "flow": {
                "flow_id": "seq.enemy.attack",
                "env": {
                  "enemy": "self",
                  "target": "controller"
                }
              }
            },
            "else": {
              "pass": null
            }
          }
        }
      ]
    }
  ]
}"#;

/// 12022 Lesson Learned — Fast play after an enemy attacks you → discover 1 clue.
///
/// Fast → Play channel charges **no** action; printed resource 1 only in costs.
pub const LESSON_LEARNED_12022_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.enemy.attack",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "step": "target"
      },
      {
        "ref": "controller"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discover_clue",
        "env": {
          "amount": 1,
          "investigator": "controller",
          "location": {
            "location_of": {
              "ref": "controller"
            }
          }
        }
      }
    }
  ]
}"#;

/// 12015 Breaking Point — revelation chained direct damage by remaining sanity.
pub const BREAKING_POINT_12015_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "seq": [
        {
          "flow": {
            "flow_id": "seq.effect.deal",
            "env": {
              "kind": "damage",
              "amount": 1,
              "direct": "true",
              "target": "controller"
            }
          }
        },
        {
          "if": {
            "pred": {
              "cmp": {
                "left": {
                  "char": {
                    "of": {
                      "ref": "controller"
                    },
                    "name": "remaining_sanity"
                  }
                },
                "op": "le",
                "right": {
                  "lit": 6
                }
              }
            },
            "then": {
              "flow": {
                "flow_id": "seq.effect.deal",
                "env": {
                  "kind": "damage",
                  "amount": 1,
                  "direct": "true",
                  "target": "controller"
                }
              }
            },
            "else": {
              "pass": null
            }
          }
        },
        {
          "if": {
            "pred": {
              "cmp": {
                "left": {
                  "char": {
                    "of": {
                      "ref": "controller"
                    },
                    "name": "remaining_sanity"
                  }
                },
                "op": "le",
                "right": {
                  "lit": 3
                }
              }
            },
            "then": {
              "flow": {
                "flow_id": "seq.effect.deal",
                "env": {
                  "kind": "damage",
                  "amount": 1,
                  "direct": "true",
                  "target": "controller"
                }
              }
            },
            "else": {
              "pass": null
            }
          }
        }
      ]
    }
  ]
}"#;

/// 10069 Bank Job — Double event play AbilitySpecIr.
///
/// *As an additional cost to play …, spend an action* is FAQ 1.6 settle cost →
/// Pay `seq.effect.spend_action` in `costs`. Non-fast Play channel still charges **its own**
/// 1 action outside `costs` (do not merge into the channel).
///
/// Effect: Ask (distribute shares) then Nest `seq.effect.gain_resource`.
pub const BANK_JOB_10069_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.spend_action",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ],
  "effects": [
    {
      "ask": {
        "ask_id": "10069:distribute_resources",
        "kind": "assign_amount",
        "bind_key": "resource_shares",
        "cont": {
          "flow": {
            "flow_id": "seq.effect.gain_resource",
            "env": {
              "amount": 8,
              "investigator": "memory:resource_shares"
            }
          }
        },
        "candidates": {
          "filter": {
            "entity": "investigator",
            "at": {
              "location_of": {
                "ref": "controller"
              }
            }
          }
        }
      }
    }
  ]
}"#;

/// 12126 Forbidden Secrets — revelation AbilitySpecIr (hook/condition/effect split).
///
/// ST.7 fail-by Ask body is **not** inlined here (would violate ST.7-in-plan rule if
/// placed after Nest pop). See [`FORBIDDEN_SECRETS_12126_ST7_FAIL_BY_EACH_JSON`].
pub const FORBIDDEN_SECRETS_12126_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "if": {
        "pred": {
          "cmp": {
            "left": {
              "char": {
                "of": {
                  "ref": "controller"
                },
                "name": "clues"
              }
            },
            "op": "eq",
            "right": {
              "lit": 0
            }
          }
        },
        "then": {
          "flow": {
            "flow_id": "seq.effect.register",
            "env": {
              "template": "keyword_surge",
              "bearer": "self"
            }
          }
        },
        "else": {
          "flow": {
            "flow_id": "seq.skill_test",
            "env": {
              "skill": "intellect",
              "difficulty": 3
            },
            "inserts": [
              {
                "at": "in_st_7_batch",
                "body": [
                  {
                    "if": {
                      "pred": {
                        "success": false
                      },
                      "then": {
                        "repeat": {
                          "times": {
                            "step": "fail_by"
                          },
                          "body": [
                            {
                              "ask": {
                                "ask_id": "12126:fail_by",
                                "kind": "choice_must",
                                "bind_key": "fail_by_choice",
                                "cont": {
                                  "if": {
                                    "pred": {
                                      "eq": [
                                        {
                                          "memory": {
                                            "key": "fail_by_choice"
                                          }
                                        },
                                        {
                                          "lit": "clue"
                                        }
                                      ]
                                    },
                                    "then": {
                                      "flow": {
                                        "flow_id": "seq.effect.place_clue",
                                        "env": {
                                          "amount": 1,
                                          "from": "controller",
                                          "to": {
                                            "location_of": {
                                              "ref": "controller"
                                            }
                                          }
                                        }
                                      }
                                    },
                                    "else": {
                                      "flow": {
                                        "flow_id": "seq.effect.deal",
                                        "env": {
                                          "kind": "horror",
                                          "amount": 1,
                                          "target": "controller"
                                        }
                                      }
                                    }
                                  }
                                },
                                "candidates": {
                                  "options": [
                                    "clue",
                                    "horror"
                                  ]
                                }
                              }
                            }
                          ]
                        }
                      },
                      "else": {
                        "pass": null
                      }
                    }
                  }
                ]
              }
            ]
          }
        }
      }
    }
  ]
}"#;

/// 12126 ST.7 `on_fail_by_each` body — closed [`EffectBody`] fragment (Ask → If → Flow).
/// Multiplicity × `fail_by` is plan expand semantics, not duplicated Seq here.
pub const FORBIDDEN_SECRETS_12126_ST7_FAIL_BY_EACH_JSON: &str = r#"[
  {
    "ask": {
      "ask_id": "12126:fail_by",
      "kind": "choice_must",
      "bind_key": "fail_by_choice",
      "cont": {
        "if": {
          "pred": {
            "eq": [
              {
                "memory": {
                  "key": "fail_by_choice"
                }
              },
              {
                "lit": "clue"
              }
            ]
          },
          "then": {
            "flow": {
              "flow_id": "seq.effect.place_clue",
              "env": {
                "amount": 1,
                "from": "controller",
                "to": {
                  "location_of": {
                    "ref": "controller"
                  }
                }
              }
            }
          },
          "else": {
            "flow": {
              "flow_id": "seq.effect.deal",
              "env": {
                "kind": "horror",
                "amount": 1,
                "target": "controller"
              }
            }
          }
        }
      },
      "candidates": {
        "options": [
          "clue",
          "horror"
        ]
      }
    }
  }
]"#;

/// 12048 Sticky Fingers — reaction after successful evasion attempt.
///
/// Same shape as 12004 Joe, with `test_kind=evasion_attempt` and colon cost
/// Pay `seq.effect.exhaust` @ source. Card limit "1 per investigator" is deck/holding, not
/// [`LimitIr`]. Twin 12054 shares this reaction tree.
pub const STICKY_FINGERS_12048_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.skill_test.st_6_determine",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "success": true
      },
      {
        "test_kind": "evasion_attempt"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.gain_resource",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// 12018 Logan Hastings — Constant: You get +1 [combat].
pub const LOGAN_HASTINGS_12018_CONSTANT_JSON: &str = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.register",
        "env": {
          "bearer": "controller",
          "lifetime": "while_in_play",
          "stat": "skill_combat",
          "op": "add",
          "value": 1
        }
      }
    }
  ]
}"#;

/// 12018 Logan Hastings — reaction after you defeat an enemy.
///
/// Hook on defeat named flow AFTER; exhaust is ability cost.
/// Same "you defeat" Cond as 01522: `controller_of(cause_source) == controller`.
pub const LOGAN_HASTINGS_12018_REACTION_JSON: &str = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.enemy.defeat",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "eq": [
      {
        "controller_of": {
          "step": "cause_source"
        }
      },
      {
        "ref": "controller"
      }
    ]
  },
  "limit": "unlimited",
  "costs": [
    {
      "flow": {
        "flow_id": "seq.effect.exhaust",
        "env": {
          "card": {
            "ref": "source"
          }
        }
      }
    }
  ],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.gain_resource",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// 12036 Gather Intel — Fast timed play when an enemy enters your location.
///
/// `ability_kind` stays `play`. Fast → Play channel charges **no** action (do not
/// invent action in `costs`). Printed resource 1 is the only cost here.
/// Hook = zone-move step (spawn/move both settle placement via `seq.zone.move`);
/// printed *when* → `WHEN`. Filter enemy→controller location is condition.
pub const GATHER_INTEL_12036_PLAY_JSON: &str = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": {
    "flow_id": "seq.zone.move",
    "slot": "simultaneous", "timing_word": "when"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "step": "subject"
              },
              "field": "card_type"
            }
          },
          {
            "lit": "enemy"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "destination"
          },
          {
            "location_of": {
              "ref": "controller"
            }
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw.investigator",
        "env": {
          "amount": 2,
          "investigator": "controller"
        }
      }
    }
  ]
}"#;

/// 12102 Pursued — revelation: put into threat area (zone move; enter-play filter).
pub const PURSUED_12102_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.zone.move",
        "env": {
          "card": "self",
          "to": {
            "threat_area_of": {
              "ref": "controller"
            }
          }
        }
      }
    }
  ]
}"#;

/// 12102 Forced — after an enemy enters your location: take 1 horror.
///
/// Printed *After* → `AFTER` (contrast 12036 Fast play *when* → `WHEN` on same step).
pub const PURSUED_12102_FORCED_JSON: &str = r#"{
  "ability_id": "forced:1",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.zone.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "proj": {
              "of": {
                "step": "subject"
              },
              "field": "card_type"
            }
          },
          {
            "lit": "enemy"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "destination"
          },
          {
            "location_of": {
              "ref": "controller"
            }
          }
        ]
      }
    ]
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "horror",
          "amount": 1,
          "target": "controller"
        }
      }
    }
  ]
}"#;

/// 12102 Activate — `[action][action]` discard this card.
///
/// Printed N=2 actions = Activate channel FoldCost → `costs: []` (not perform).
pub const PURSUED_12102_ACTION_JSON: &str = r#"{
  "ability_id": "action:2",
  "ability_kind": "action",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.discard_card",
        "env": {
          "card": "self"
        }
      }
    }
  ]
}"#;

/// 12103 Syndicate Obligations — Forced after spend ≥1 resource: take 1 damage.
///
/// Hooks the **spend** envelope (`seq.effect.spend_resources`), not bare lose.
/// Amount ≥1 is runtime filter (not Cond yet).
pub const SYNDICATE_12103_FORCED_JSON: &str = r#"{
  "ability_id": "forced:1",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.spend_resources",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "damage",
          "amount": 1,
          "target": "controller"
        }
      }
    }
  ]
}"#;

/// 12104 Wounded — Forced first move each turn: take 1 damage.
///
/// Subject=controller filter is a runtime/Cond gap (do not misuse `performing_is`,
/// which is skill-test-scoped). Limit carries the "first … each turn" quota.
pub const WOUNDED_12104_FORCED_JSON: &str = r#"{
  "ability_id": "forced:1",
  "ability_kind": "forced",
  "hook": {
    "flow_id": "seq.effect.move",
    "slot": "after",
    "timing_word": "after"
  },
  "condition": {
    "all": [
      {
        "eq": [
          {
            "step": "subject_kind"
          },
          {
            "lit": "investigator"
          }
        ]
      },
      {
        "eq": [
          {
            "step": "subject"
          },
          {
            "ref": "controller"
          }
        ]
      }
    ]
  },
  "limit": {
    "once_per": "turn"
  },
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.effect.deal",
        "env": {
          "kind": "damage",
          "amount": 1,
          "target": "controller"
        }
      }
    }
  ]
}"#;

/// 12124 Cosmic Evils — revelation must-choose (Peril keyword is mount, not this IR).
///
/// Ask kind = pi-catalog `choose_branch`. Agenda doom may advance (env flag).
/// Punish branch = Seq(direct damage, direct horror, register surge).
pub const COSMIC_EVILS_12124_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "ask": {
        "ask_id": "12124:revelation",
        "kind": "choose_branch",
        "bind_key": "revelation_choice",
        "cont": {
          "if": {
            "pred": {
              "eq": [
                {
                  "memory": {
                    "key": "revelation_choice"
                  }
                },
                {
                  "lit": "agenda"
                }
              ]
            },
            "then": {
              "then": {
                "before": {
                  "flow": {
                    "flow_id": "seq.effect.place_doom",
                    "env": {
                      "amount": 1,
                      "target": "current_agenda"
                    }
                  }
                },
                "then": {
                  "flow": {
                    "flow_id": "seq.agenda.advance",
                    "env": {}
                  }
                }
              }
            },
            "else": {
              "seq": [
                {
                  "flow": {
                    "flow_id": "seq.effect.deal",
                    "env": {
                      "kind": "damage",
                      "amount": 1,
                      "direct": "true",
                      "target": "controller"
                    }
                  }
                },
                {
                  "flow": {
                    "flow_id": "seq.effect.deal",
                    "env": {
                      "kind": "horror",
                      "amount": 1,
                      "target": "controller",
                      "direct": "true"
                    }
                  }
                },
                {
                  "flow": {
                    "flow_id": "seq.effect.register",
                    "env": {
                      "template": "keyword_surge",
                      "bearer": "self"
                    }
                  }
                }
              ]
            }
          }
        },
        "candidates": {
          "options": [
            "agenda",
            "punish"
          ]
        }
      }
    }
  ]
}"#;

/// 12128 Wild Compulsion — revelation skill test; ST.7 fail-by-each Ask companion.
pub const WILD_COMPULSION_12128_REVELATION_JSON: &str = r#"{
  "ability_id": "revelation:0",
  "ability_kind": "revelation",
  "hook": {
    "flow_id": "seq.enter_hand",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "costs": [],
  "effects": [
    {
      "flow": {
        "flow_id": "seq.skill_test",
        "env": {
          "skill": "willpower",
          "difficulty": 3
        },
        "inserts": [
          {
            "at": "in_st_7_batch",
            "body": [
              {
                "if": {
                  "pred": {
                    "success": false
                  },
                  "then": {
                    "repeat": {
                      "times": {
                        "step": "fail_by"
                      },
                      "body": [
                        {
                          "ask": {
                            "ask_id": "12128:fail_by",
                            "kind": "choose_branch",
                            "bind_key": "fail_by_choice",
                            "cont": {
                              "if": {
                                "pred": {
                                  "eq": [
                                    {
                                      "memory": {
                                        "key": "fail_by_choice"
                                      }
                                    },
                                    {
                                      "lit": "discard"
                                    }
                                  ]
                                },
                                "then": {
                                  "flow": {
                                    "flow_id": "seq.effect.discard_card",
                                    "env": {
                                      "from": "hand",
                                      "amount": 1,
                                      "mode": "random",
                                      "investigator": "controller"
                                    }
                                  }
                                },
                                "else": {
                                  "flow": {
                                    "flow_id": "seq.effect.lose_resources",
                                    "env": {
                                      "amount": 1,
                                      "investigator": "controller"
                                    }
                                  }
                                }
                              }
                            },
                            "candidates": {
                              "options": [
                                "discard",
                                "resource"
                              ]
                            }
                          }
                        }
                      ]
                    }
                  },
                  "else": {
                    "pass": null
                  }
                }
              }
            ]
          }
        ]
      }
    }
  ]
}"#;

/// 12128 ST.7 `on_fail_by_each` — Ask discard-random hand card **or** lose 1 resource.
pub const WILD_COMPULSION_12128_ST7_FAIL_BY_EACH_JSON: &str = r#"[
  {
    "ask": {
      "ask_id": "12128:fail_by",
      "kind": "choose_branch",
      "bind_key": "fail_by_choice",
      "cont": {
        "if": {
          "pred": {
            "eq": [
              {
                "memory": {
                  "key": "fail_by_choice"
                }
              },
              {
                "lit": "discard"
              }
            ]
          },
          "then": {
            "flow": {
              "flow_id": "seq.effect.discard_card",
              "env": {
                "from": "hand",
                "amount": 1,
                "mode": "random",
                "investigator": "controller"
              }
            }
          },
          "else": {
            "flow": {
              "flow_id": "seq.effect.lose_resources",
              "env": {
                "amount": 1,
                "investigator": "controller"
              }
            }
          }
        }
      },
      "candidates": {
        "options": [
          "discard",
          "resource"
        ]
      }
    }
  }
]"#;

#[cfg(test)]
mod tests {
    use super::*;

    fn st_body(inserts: &[SkillTestInsert], at: SkillTestInsertAt) -> &EffectBody {
        skill_test_insert_body(inserts, at).unwrap_or_else(|| panic!("missing insert {at:?}"))
    }

    /// Apply bodies wrap success/fail in `if`; tests inspect the then-side.
    fn apply_if_then(inserts: &[SkillTestInsert]) -> &EffIr {
        let apply = st_body(inserts, SkillTestInsertAt::InSt7Batch);
        match apply.steps.as_slice() {
            [EffIr::If { then, .. }] => then.as_ref(),
            other => panic!("expected apply if-wrapper, got {other:?}"),
        }
    }

    fn pay_flow(flow_id: &str, env: BTreeMap<String, EnvValue>) -> EffIr {
        EffIr::Flow {
            flow_id: flow_id.into(),
            env,
            inserts: Vec::new(),
        }
    }

    fn pay_exhaust_source() -> EffIr {
        let mut env = BTreeMap::new();
        env.insert(
            "card".into(),
            EnvValue::Val(Val::entity(EntityRef::Source)),
        );
        pay_flow("seq.effect.exhaust", env)
    }

    fn pay_discard_source() -> EffIr {
        let mut env = BTreeMap::new();
        env.insert(
            "card".into(),
            EnvValue::Val(Val::entity(EntityRef::Source)),
        );
        pay_flow("seq.effect.discard_card", env)
    }

    fn pay_spend_resources(amount: i32) -> EffIr {
        let mut env = BTreeMap::new();
        env.insert("amount".into(), EnvValue::Int(amount));
        env.insert(
            "investigator".into(),
            EnvValue::Str("controller".into()),
        );
        pay_flow("seq.effect.spend_resources", env)
    }

    fn pay_spend_action(amount: i32) -> EffIr {
        let mut env = BTreeMap::new();
        env.insert("amount".into(), EnvValue::Int(amount));
        env.insert(
            "investigator".into(),
            EnvValue::Str("controller".into()),
        );
        pay_flow("seq.effect.spend_action", env)
    }

    fn pay_spend_token(token: &str, amount: i32) -> EffIr {
        let mut env = BTreeMap::new();
        env.insert("token".into(), EnvValue::Str(token.into()));
        env.insert("amount".into(), EnvValue::Int(amount));
        env.insert(
            "card".into(),
            EnvValue::Val(Val::entity(EntityRef::Source)),
        );
        pay_flow("seq.effect.spend_token", env)
    }

    #[test]
    fn joe_12004_loads_and_is_coherent() {
        let spec = load_ability_json(JOE_12004_REACTION_JSON).expect("load");
        assert_eq!(spec.ability_id, "reaction:0");
        assert_eq!(spec.ability_kind, AbilityKind::Reaction);
        assert_eq!(spec.hook.flow_id, "seq.skill_test.st_6_determine");
        assert_eq!(spec.hook.slot, HookSlot::After);
        assert_eq!(spec.hook.slot.to_st_step_runtime_str(), None);
        assert_eq!(
            spec.hook.slot.to_timing_slot(),
            Some(crate::seq::TimingSlot::After)
        );

        let norm = spec.condition.normalize();
        match norm {
            Cond::Tagged(CondTagged::All(xs)) => {
                assert_eq!(xs.len(), 2);
                assert!(matches!(
                    &xs[0],
                    Cond::Tagged(CondTagged::Success(true))
                ));
                assert!(matches!(
                    &xs[1],
                    Cond::Tagged(CondTagged::TestKind(TestKind::Investigation))
                ));
            }
            other => panic!("expected All, got {other:?}"),
        }

        assert_eq!(
            spec.limit,
            LimitIr::OncePer {
                once_per: LimitPeriod::Round
            }
        );
        assert!(spec.costs.steps().is_empty());

        match &spec.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.draw.investigator");
                assert_eq!(env.get("amount"), Some(&EnvValue::Int(1)));
                assert_eq!(
                    env.get("investigator"),
                    Some(&EnvValue::Str("controller".into()))
                );
            }
            other => panic!("expected nest, got {other:?}"),
        }
    }

    #[test]
    fn ability_kind_free_loads_rejects_free_triggered() {
        let ok = r#"{
  "ability_id": "free:0",
  "ability_kind": "free",
  "hook": {
    "flow_id": "seq.draw.investigator",
    "slot": "simultaneous", "timing_word": "when"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "effects": [
    {
      "pass": null
    }
  ]
}"#;
        let spec = load_ability_json(ok).expect("free");
        assert_eq!(spec.ability_kind, AbilityKind::Free);

        let bad = ok.replace("\"free\"", "\"free_triggered\"");
        assert!(
            load_ability_json(&bad).is_err(),
            "legacy free_triggered must fail"
        );
    }

    #[test]
    fn emergency_cache_01088_play_loads_and_round_trips() {
        let spec = load_ability_json(EMERGENCY_CACHE_01088_PLAY_JSON).expect("play");
        assert_eq!(spec.ability_id, "play:0");
        assert_eq!(spec.ability_kind, AbilityKind::Play);
        assert_eq!(spec.hook.flow_id, "seq.ability.resolve");
        assert_eq!(spec.hook.slot, HookSlot::Resolve);
        assert!(spec.costs.steps().is_empty(), "printed resource is Play channel");
        match &spec.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.effect.gain_resource");
                assert_eq!(env.get("amount"), Some(&EnvValue::Int(3)));
                assert_eq!(
                    env.get("investigator"),
                    Some(&EnvValue::Str("controller".into()))
                );
            }
            other => panic!("expected nest, got {other:?}"),
        }

        let again = serde_json::to_string(&spec).unwrap();
        let spec2 = load_ability_json(&again).unwrap();
        assert_eq!(spec, spec2);
    }

    #[test]
    fn sticky_fingers_12048_reaction_loads_and_round_trips() {
        let spec = load_ability_json(STICKY_FINGERS_12048_REACTION_JSON).expect("12048");
        assert_eq!(spec.ability_id, "reaction:0");
        assert_eq!(spec.ability_kind, AbilityKind::Reaction);
        assert_eq!(spec.hook.flow_id, "seq.skill_test.st_6_determine");
        assert_eq!(spec.hook.slot, HookSlot::After);
        assert_eq!(spec.costs, PayBody::one(pay_exhaust_source()));
        let norm = spec.condition.normalize();
        match norm {
            Cond::Tagged(CondTagged::All(xs)) => {
                assert_eq!(xs.len(), 2);
                assert!(matches!(
                    &xs[0],
                    Cond::Tagged(CondTagged::Success(true))
                ));
                assert!(matches!(
                    &xs[1],
                    Cond::Tagged(CondTagged::TestKind(TestKind::EvasionAttempt))
                ));
            }
            other => panic!("expected All, got {other:?}"),
        }
        match &spec.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.effect.gain_resource");
                assert_eq!(env.get("amount"), Some(&EnvValue::Int(1)));
            }
            other => panic!("expected nest, got {other:?}"),
        }
        let again = serde_json::to_string(&spec).unwrap();
        assert_eq!(load_ability_json(&again).unwrap(), spec);
    }

    #[test]
    fn logan_hastings_12018_reaction_loads_and_round_trips() {
        let constant = load_ability_json(LOGAN_HASTINGS_12018_CONSTANT_JSON).expect("12018 constant");
        assert_eq!(constant.ability_kind, AbilityKind::Constant);
        match &constant.effects.steps[0] {
            EffIr::Flow { env, .. } => {
                assert_eq!(env.get("stat"), Some(&EnvValue::Str("skill_combat".into())));
                assert_eq!(env.get("lifetime"), Some(&EnvValue::Str("while_in_play".into())));
            }
            other => panic!("expected combat FoldStat, got {other:?}"),
        }
        let again_c = serde_json::to_string(&constant).unwrap();
        assert_eq!(load_ability_json(&again_c).unwrap(), constant);

        let spec = load_ability_json(LOGAN_HASTINGS_12018_REACTION_JSON).expect("12018");
        assert_eq!(spec.ability_kind, AbilityKind::Reaction);
        assert_eq!(spec.hook.flow_id, "seq.enemy.defeat");
        assert_eq!(spec.hook.slot, HookSlot::After);
        assert_eq!(
            spec.condition.normalize(),
            Cond::eq(
                Val::controller_of(Val::step(StepField::CauseSource)),
                Val::entity(EntityRef::Controller)
            )
        );
        assert_eq!(spec.costs, PayBody::one(pay_exhaust_source()));
        match &spec.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.effect.gain_resource");
                assert_eq!(env.get("amount"), Some(&EnvValue::Int(1)));
            }
            other => panic!("expected nest, got {other:?}"),
        }
        let again = serde_json::to_string(&spec).unwrap();
        assert_eq!(load_ability_json(&again).unwrap(), spec);
    }

    #[test]
    fn play_form_fast_on_play_loads_standard_default() {
        let cache = load_ability_json(EMERGENCY_CACHE_01088_PLAY_JSON).expect("01088");
        assert_eq!(cache.play_form, PlayForm::PlayAction);
        assert!(!cache.play_form.waives_play_action());

        let cryptic = load_ability_json(CRYPTIC_RESEARCH_01543_PLAY_JSON).expect("01543");
        assert_eq!(cryptic.play_form, PlayForm::FastWindow);
        assert!(cryptic.play_form.waives_play_action());
        assert_eq!(
            cryptic.condition.normalize(),
            Cond::eq(
                Val::entity(EntityRef::Controller),
                Val::entity(EntityRef::ActiveInvestigator)
            )
        );

        let hunch = load_ability_json(WORKING_A_HUNCH_01537_PLAY_JSON).expect("01537");
        assert_eq!(hunch.play_form, PlayForm::FastWindow);
        assert_eq!(
            hunch.condition.normalize(),
            Cond::eq(
                Val::entity(EntityRef::Controller),
                Val::entity(EntityRef::ActiveInvestigator)
            )
        );

        for json in [
            EVIDENCE_01522_PLAY_JSON,
            LOOK_WHAT_I_FOUND_01579_PLAY_JSON,
            DODGE_01523_PLAY_JSON,
            WARD_OF_PROTECTION_01565_PLAY_JSON,
            COUNTERATTACK_12026_PLAY_JSON,
            LESSON_LEARNED_12022_PLAY_JSON,
            GATHER_INTEL_12036_PLAY_JSON,
        ] {
            let spec = load_ability_json(json).unwrap();
            assert_eq!(
                spec.play_form,
                PlayForm::FastTiming,
                "timed Fast play must set play_form=fast_timing ({})",
                spec.ability_id
            );
            assert_eq!(spec.ability_kind, AbilityKind::Play);
        }

        let bad = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "play_form": "fast_window",
  "hook": { "flow_id": "seq.enemy.defeat", "slot": "after", "timing_word": "after" },
  "condition": { "always": null },
  "limit": "unlimited",
  "costs": [],
  "effects": [{ "flow": { "flow_id": "seq.draw.investigator", "env": { "amount": 1, "investigator": "controller" } } }]
}"#;
        assert!(matches!(
            load_ability_json(bad),
            Err(AbilityIrError::PlayFormOnNonPlay)
        ));
    }

    #[test]
    fn gather_intel_12036_fast_timed_play_loads() {
        let spec = load_ability_json(GATHER_INTEL_12036_PLAY_JSON).expect("12036");
        assert_eq!(spec.ability_kind, AbilityKind::Play);
        assert_eq!(spec.play_form, PlayForm::FastTiming);
        assert_eq!(spec.hook.flow_id, "seq.zone.move");
        assert_eq!(spec.hook.slot, HookSlot::Simultaneous);
        assert!(spec.costs.steps().is_empty(), "printed resource is Play channel");
        let norm = spec.condition.normalize();
        match norm {
            Cond::Tagged(CondTagged::All(xs)) => {
                assert_eq!(xs.len(), 2);
                assert_eq!(
                    xs[0],
                    Cond::eq(
                        Val::proj(Val::step(StepField::Subject), ProjField::CardType),
                        Val::lit_str("enemy"),
                    )
                );
                assert_eq!(
                    xs[1],
                    Cond::eq(
                        Val::step(StepField::Destination),
                        Val::location_of(Val::entity(EntityRef::Controller)),
                    )
                );
            }
            other => panic!("expected All filter, got {other:?}"),
        }
        match &spec.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.draw.investigator");
                assert_eq!(env.get("amount"), Some(&EnvValue::Int(2)));
            }
            other => panic!("expected nest, got {other:?}"),
        }
        let again = serde_json::to_string(&spec).unwrap();
        assert_eq!(load_ability_json(&again).unwrap(), spec);
    }

    #[test]
    fn pursued_12102_three_units_load() {
        let rev = load_ability_json(PURSUED_12102_REVELATION_JSON).expect("rev");
        assert_eq!(rev.ability_kind, AbilityKind::Revelation);
        assert_eq!(rev.hook.flow_id, "seq.enter_hand");
        match &rev.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.zone.move");
                assert_eq!(env.get("to"), Some(&EnvValue::Val(Val::threat_area_of(Val::entity(EntityRef::Controller)))));
            }
            other => panic!("expected nest, got {other:?}"),
        }

        let forced = load_ability_json(PURSUED_12102_FORCED_JSON).expect("forced");
        assert_eq!(forced.ability_kind, AbilityKind::Forced);
        assert_eq!(forced.hook.slot, HookSlot::After);
        match &forced.effects.steps[0] {
            EffIr::Flow { flow_id, .. } => assert_eq!(flow_id, "seq.effect.deal"),
            other => panic!("expected nest, got {other:?}"),
        }

        let act = load_ability_json(PURSUED_12102_ACTION_JSON).expect("action");
        assert_eq!(act.ability_kind, AbilityKind::Action);
        assert!(act.costs.steps().is_empty(), "activate [action]x2 is channel");
        match &act.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.effect.discard_card");
                assert_eq!(env.get("card"), Some(&EnvValue::Str("self".into())));
            }
            other => panic!("expected nest, got {other:?}"),
        }
    }

    #[test]
    fn weakness_12103_12104_forced_load() {
        let s = load_ability_json(SYNDICATE_12103_FORCED_JSON).expect("12103");
        assert_eq!(s.hook.flow_id, "seq.effect.spend_resources");
        match &s.effects.steps[0] {
            EffIr::Flow { flow_id, .. } => assert_eq!(flow_id, "seq.effect.deal"),
            other => panic!("expected nest, got {other:?}"),
        }

        let w = load_ability_json(WOUNDED_12104_FORCED_JSON).expect("12104");
        assert_eq!(w.hook.flow_id, "seq.effect.move");
        assert_eq!(
            w.limit,
            LimitIr::OncePer {
                once_per: LimitPeriod::Turn
            }
        );
        assert_eq!(
            w.condition.normalize(),
            Cond::all(vec![
                Cond::eq(
                    Val::step(StepField::SubjectKind),
                    Val::lit_str("investigator"),
                ),
                Cond::eq(
                    Val::step(StepField::Subject),
                    Val::entity(EntityRef::Controller),
                ),
            ]),
            "12104 you-move → subject_kind + subject=controller"
        );
        let again = serde_json::to_string(&w).unwrap();
        assert_eq!(load_ability_json(&again).unwrap(), w);
    }

    #[test]
    fn cosmic_evils_12124_revelation_choice_loads() {
        let spec = load_ability_json(COSMIC_EVILS_12124_REVELATION_JSON).expect("12124");
        assert_eq!(spec.ability_kind, AbilityKind::Revelation);
        assert_eq!(spec.hook.flow_id, "seq.enter_hand");
        match &spec.effects.steps[0] {
            EffIr::Ask {
                ask_id, kind, bind_key, cont, ..
            } => {
                assert_eq!(ask_id, "12124:revelation");
                assert_eq!(kind, "choose_branch");
                assert_eq!(bind_key, "revelation_choice");
                match cont.as_ref() {
                    EffIr::If {
                        then, else_branch, ..
                    } => {
                        match then.as_ref() {
                            EffIr::Then { before, then: after } => {
                                match before.group.as_slice() {
                                    [EffIr::Flow { flow_id, env, .. }] => {
                                        assert_eq!(flow_id, "seq.effect.place_doom");
                                        assert_eq!(
                                            env.get("target"),
                                            Some(&EnvValue::Str("current_agenda".into()))
                                        );
                                        assert!(!env.contains_key("may_advance"));
                                    }
                                    other => panic!("expected place_doom before, got {other:?}"),
                                }
                                match after.group.as_slice() {
                                    [EffIr::Flow { flow_id, env, .. }] => {
                                        assert_eq!(flow_id, "seq.agenda.advance");
                                        assert!(env.is_empty(), "agenda.advance IR needs no env");
                                    }
                                    other => panic!("expected agenda.advance then, got {other:?}"),
                                }
                            }
                            other => panic!("expected place Then advance, got {other:?}"),
                        }
                        match else_branch.as_ref() {
                            EffIr::Seq(xs) => {
                                assert_eq!(xs.len(), 3);
                                match &xs[2] {
                                    EffIr::Flow { flow_id, .. } => {
                                        assert_eq!(flow_id, "seq.effect.register")
                                    }
                                    other => panic!("expected surge nest, got {other:?}"),
                                }
                            }
                            other => panic!("expected punish seq, got {other:?}"),
                        }
                    }
                    other => panic!("expected if cont, got {other:?}"),
                }
            }
            other => panic!("expected ask, got {other:?}"),
        }
        let again = serde_json::to_string(&spec).unwrap();
        assert_eq!(load_ability_json(&again).unwrap(), spec);
    }

    #[test]
    fn wild_compulsion_12128_revelation_and_st7_load() {
        let spec = load_ability_json(WILD_COMPULSION_12128_REVELATION_JSON).expect("12128");
        match &spec.effects.steps[0] {
            EffIr::Flow { env, .. } => {
                assert_eq!(env.get("skill"), Some(&EnvValue::Str("willpower".into())));
                assert_eq!(env.get("difficulty"), Some(&EnvValue::Int(3)));
            }
            other => panic!("expected nest, got {other:?}"),
        }
        let eff = load_eff_json(WILD_COMPULSION_12128_ST7_FAIL_BY_EACH_JSON).expect("st7");
        match &eff.steps[0] {
            EffIr::Ask { kind, cont, .. } => {
                assert_eq!(kind, "choose_branch");
                match cont.as_ref() {
                    EffIr::If {
                        then, else_branch, ..
                    } => {
                        match then.as_ref() {
                            EffIr::Flow { flow_id, env, .. } => {
                                assert_eq!(flow_id, "seq.effect.discard_card");
                                assert_eq!(env.get("mode"), Some(&EnvValue::Str("random".into())));
                            }
                            other => panic!("expected discard nest, got {other:?}"),
                        }
                        match else_branch.as_ref() {
                            EffIr::Flow { flow_id, .. } => {
                                assert_eq!(flow_id, "seq.effect.lose_resources")
                            }
                            other => panic!("expected lose nest, got {other:?}"),
                        }
                    }
                    other => panic!("expected if, got {other:?}"),
                }
            }
            other => panic!("expected ask, got {other:?}"),
        }
    }

    #[test]
    fn emergency_cache_12089_aliases_01088() {
        let a = load_ability_json(EMERGENCY_CACHE_01088_PLAY_JSON).unwrap();
        let b = load_ability_json(EMERGENCY_CACHE_12089_PLAY_JSON).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.ability_kind, AbilityKind::Play);
    }

    #[test]
    fn emergency_cache_01588_aliases_01088() {
        let a = load_ability_json(EMERGENCY_CACHE_01088_PLAY_JSON).unwrap();
        let b = load_ability_json(EMERGENCY_CACHE_01588_PLAY_JSON).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn rcore_r2_player_and_locations_load() {
        let ammo = load_ability_json(EXTRA_AMMUNITION_01526_PLAY_JSON).expect("01526");
        match &ammo.effects.steps[0] {
            EffIr::Ask {
                candidates,
                cont,
                ..
            } => {
                match candidates {
                    CandidatesIr::Filter(f) => {
                        assert_eq!(f.entity, FilterEntity::Card);
                        let traits = f.traits.as_ref().expect("Firearm trait");
                        assert_eq!(traits.all_list(), &["Firearm".to_string()]);
                        assert!(f.owned_by.is_none(), "owned_by is ownership, not control");
                        assert_eq!(
                            f.controlled_by.as_ref(),
                            Some(&Val::each_in(SetSpec::matching_at(
                                FilterEntity::Investigator,
                                Some(Val::location_of(Val::entity(EntityRef::Controller))),
                            ))),
                            "controlled by an investigator at your location"
                        );
                        assert!(
                            f.at.is_none(),
                            "control is controlled_by; do not use location-only at"
                        );
                    }
                    other => panic!("expected filter, got {other:?}"),
                }
                match cont.as_ref() {
                    EffIr::Flow { flow_id, env, .. } => {
                        assert_eq!(flow_id, "seq.effect.place_token");
                        assert_eq!(env.get("token"), Some(&EnvValue::Str("ammo".into())));
                        assert_eq!(env.get("amount"), Some(&EnvValue::Int(3)));
                    }
                    other => panic!("expected place_token, got {other:?}"),
                }
            }
            other => panic!("expected ask, got {other:?}"),
        }

        let cryptic = load_ability_json(CRYPTIC_RESEARCH_01543_PLAY_JSON).expect("01543");
        assert_eq!(cryptic.play_form, PlayForm::FastWindow);
        match &cryptic.effects.steps[0] {
            EffIr::Ask { cont, .. } => match cont.as_ref() {
                EffIr::Flow { flow_id, env, .. } => {
                    assert_eq!(flow_id, "seq.draw.investigator");
                    assert_eq!(env.get("amount"), Some(&EnvValue::Int(3)));
                }
                other => panic!("expected draw flow, got {other:?}"),
            },
            other => panic!("expected ask, got {other:?}"),
        }

        let pick = load_ability_json(PICKPOCKETING_01546_REACTION_JSON).expect("01546");
        assert_eq!(pick.hook.flow_id, "seq.effect.evade");
        assert_eq!(
            pick.condition.normalize(),
            Cond::eq(Val::step(StepField::Actor), Val::entity(EntityRef::Controller))
        );
        assert_eq!(pick.costs, PayBody::one(pay_exhaust_source()));

        let foot = load_ability_json(RABBITS_FOOT_01575_REACTION_JSON).expect("01575");
        assert_eq!(foot.hook.flow_id, "seq.skill_test.st_6_determine");
        assert_eq!(foot.hook.slot, HookSlot::After);
        assert_eq!(
            foot.condition.normalize(),
            Cond::Tagged(CondTagged::All(vec![
                Cond::Tagged(CondTagged::Success(false)),
                Cond::Tagged(CondTagged::PerformingIs(EntityRef::Controller)),
            ]))
        );
        assert_eq!(foot.costs, PayBody::one(pay_exhaust_source()));

        let south = load_ability_json(SOUTHSIDE_01126_ACTION_JSON).expect("01126");
        assert!(matches!(south.limit, LimitIr::OncePer { once_per: LimitPeriod::Game }));
        match &south.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.draw.investigator");
                assert_eq!(env.get("amount"), Some(&EnvValue::Int(3)));
            }
            other => panic!("expected draw flow, got {other:?}"),
        }

        let mary = load_ability_json(ST_MARYS_01128_ACTION_JSON).expect("01128");
        match &mary.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.effect.heal");
                assert_eq!(env.get("kind"), Some(&EnvValue::Str("damage".into())));
                assert_eq!(env.get("amount"), Some(&EnvValue::Int(3)));
            }
            other => panic!("expected heal, got {other:?}"),
        }

        let dt_res = load_ability_json(DOWNTOWN_01130_ACTION_JSON).expect("01130");
        match &dt_res.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.effect.gain_resource");
                assert_eq!(
                    env.get("investigator"),
                    Some(&EnvValue::Str("triggerer".into()))
                );
            }
            other => panic!("expected gain, got {other:?}"),
        }

        let dt_hor = load_ability_json(DOWNTOWN_01131_ACTION_JSON).expect("01131");
        match &dt_hor.effects.steps[0] {
            EffIr::Flow { env, .. } => {
                assert_eq!(env.get("kind"), Some(&EnvValue::Str("horror".into())));
                assert_eq!(env.get("amount"), Some(&EnvValue::Int(3)));
            }
            other => panic!("expected heal horror, got {other:?}"),
        }

        let attic = load_ability_json(ATTIC_01113_FORCED_JSON).expect("01113");
        assert_eq!(attic.hook.flow_id, "seq.effect.move");
        assert_eq!(
            attic.condition.normalize(),
            Cond::all(vec![
                Cond::eq(
                    Val::step(StepField::SubjectKind),
                    Val::lit_str("investigator"),
                ),
                Cond::eq(
                    Val::step(StepField::Destination),
                    Val::location_of(Val::entity(EntityRef::Source)),
                ),
            ]),
            "move filters use subject_kind, not proj(card_type)"
        );
        match &attic.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.effect.deal");
                assert_eq!(
                    env.get("target"),
                    Some(&EnvValue::Val(Val::step(StepField::Subject))),
                    "take_horror uses env.target (aligned with take_damage)"
                );
                assert!(env.get("investigator").is_none());
            }
            other => panic!("expected horror, got {other:?}"),
        }

        let cellar = load_ability_json(CELLAR_01114_FORCED_JSON).expect("01114");
        match &cellar.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.effect.deal");
                assert_eq!(env.get("target"), Some(&EnvValue::Val(Val::step(StepField::Subject))));
                assert!(env.get("investigator").is_none());
            }
            other => panic!("expected damage, got {other:?}"),
        }

        for json in [
            EXTRA_AMMUNITION_01526_PLAY_JSON,
            CRYPTIC_RESEARCH_01543_PLAY_JSON,
            PICKPOCKETING_01546_REACTION_JSON,
            RABBITS_FOOT_01575_REACTION_JSON,
            SOUTHSIDE_01126_ACTION_JSON,
            ST_MARYS_01128_ACTION_JSON,
            DOWNTOWN_01130_ACTION_JSON,
            DOWNTOWN_01131_ACTION_JSON,
            ATTIC_01113_FORCED_JSON,
            CELLAR_01114_FORCED_JSON,
        ] {
            let spec = load_ability_json(json).unwrap();
            let again = serde_json::to_string(&spec).unwrap();
            assert_eq!(load_ability_json(&again).unwrap(), spec);
        }
    }

    #[test]
    fn rcore_r3_fight_cancel_revelation_locations_load() {
        let backstab = load_ability_json(BACKSTAB_01551_PLAY_JSON).expect("01551");
        assert_eq!(backstab.action_type, Some(ActionTypeIr::Fight));
        assert!(
            backstab.effects.steps.iter().all(|s| !matches!(
                s,
                EffIr::Flow { flow_id, .. } if flow_id == "seq.action.fight"
            )),
            "01551 must not nest seq.action.fight shell in ability effects"
        );
        match &backstab.effects.steps[0] {
            EffIr::Ask {
                bind_key,
                cont,
                ..
            } => {
                assert_eq!(bind_key, "picked_enemy");
                match cont.as_ref() {
                    EffIr::Flow {
                        flow_id,
                        env,
                        inserts,
                        ..
                    } => {
                        let begin = skill_test_insert_body(inserts, SkillTestInsertAt::AfterSt1Frame);
                        assert_eq!(flow_id, "seq.skill_test", "unified flow_id+env like Flow");
                        assert_eq!(env.get("skill"), Some(&EnvValue::Str("agility".into())));
                        assert_eq!(
                            env.get("test_kind"),
                            Some(&EnvValue::Str("attack".into()))
                        );
                        assert_eq!(
                            env.get("enemy"),
                            Some(&EnvValue::Str("memory:picked_enemy".into()))
                        );
                        let begin = begin.as_ref().expect("begin ST.1 Fold");
                        match &begin.steps[0] {
                            EffIr::Flow {
                                flow_id, env, ..
                            } => {
                                assert_eq!(flow_id, "seq.effect.register");
                                assert!(env.get("template").is_none(), "no factory-name sugar");
                                assert_eq!(
                                    env.get("duration"),
                                    Some(&EnvValue::Str("this_skill_test".into()))
                                );
                                assert_eq!(
                                    env.get("plan_kind"),
                                    Some(&EnvValue::Str("attack_damage".into()))
                                );
                                assert_eq!(env.get("op"), Some(&EnvValue::Str("add".into())));
                                assert_eq!(env.get("value"), Some(&EnvValue::Int(2)));
                                assert_eq!(
                                    env.get("apply_mode"),
                                    Some(&EnvValue::Str("consume_choose_one_leg".into()))
                                );
                            }
                            other => panic!("expected register FoldStat begin, got {other:?}"),
                        }
                        let on_ok = apply_if_then(inserts);
                        match on_ok {
                            EffIr::Flow {
                                flow_id: deal_id,
                                env: deal_env,
                                ..
                            } => {
                                assert_eq!(deal_id, "seq.effect.deal");
                                assert_eq!(deal_env.get("amount"), Some(&EnvValue::Int(1)));
                                assert_eq!(
                                    deal_env.get("enemy"),
                                    Some(&EnvValue::Str("memory:picked_enemy".into()))
                                );
                                assert!(
                                    deal_env.get("damage_bonus").is_none(),
                                    "deal must not carry damage_bonus sugar; Fold is register"
                                );
                                assert_eq!(
                                    deal_env.get("kind"),
                                    Some(&EnvValue::Str("damage".into()))
                                );
                            }
                            other => panic!("expected deal on_success, got {other:?}"),
                        }
                    }
                    other => panic!("expected skill_test under Ask, got {other:?}"),
                }
            }
            other => panic!("expected Ask wrapping attack skill_test, got {other:?}"),
        }

        let look = load_ability_json(LOOK_WHAT_I_FOUND_01579_PLAY_JSON).expect("01579");
        assert_eq!(look.hook.flow_id, "seq.skill_test.st_6_determine");
        assert_eq!(look.hook.slot, HookSlot::After);
        assert_eq!(
            look.condition.normalize(),
            Cond::all(vec![
                Cond::Tagged(CondTagged::Success(false)),
                Cond::Tagged(CondTagged::TestKind(TestKind::Investigation)),
                Cond::Tagged(CondTagged::PerformingIs(EntityRef::Controller)),
                Cond::Tagged(CondTagged::Cmp {
                    left: Val::step(StepField::FailBy),
                    op: CmpOp::Le,
                    right: Val::lit_int(2),
                }),
            ])
        );

        let paranoia = load_ability_json(PARANOIA_01597_REVELATION_JSON).expect("01597");
        match &paranoia.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.effect.lose_resources");
                assert_eq!(env.get("all"), Some(&EnvValue::Str("true".into())));
            }
            other => panic!("expected lose_resources, got {other:?}"),
        }

        let dodge = load_ability_json(DODGE_01523_PLAY_JSON).expect("01523");
        assert_eq!(dodge.hook.flow_id, "seq.enemy.attack");
        assert_eq!(dodge.hook.slot, HookSlot::Simultaneous);
        match &dodge.effects.steps[0] {
            EffIr::Flow { flow_id, .. } => assert_eq!(flow_id, "seq.interrupt.cancel"),
            other => panic!("expected cancel, got {other:?}"),
        }

        let ward = load_ability_json(WARD_OF_PROTECTION_01565_PLAY_JSON).expect("01565");
        assert_eq!(ward.hook.flow_id, "seq.enter_hand");
        assert_eq!(ward.hook.slot, HookSlot::Simultaneous);
        assert_eq!(ward.hook.timing_word.as_deref(), Some("when"));
        let retired = WARD_OF_PROTECTION_01565_PLAY_JSON.replace(
            "\"flow_id\": \"seq.enter_hand\"",
            "\"flow_id\": \"seq.draw.encounter.g1_draw\"",
        );
        assert!(load_ability_json(&retired).is_err());
        assert_eq!(
            ward.condition.normalize(),
            Cond::all(vec![
                Cond::eq(
                    Val::step(StepField::Actor),
                    Val::entity(EntityRef::Controller),
                ),
                Cond::eq(
                    Val::proj(Val::step(StepField::Subject), ProjField::CardType),
                    Val::lit_str("treachery"),
                ),
                Cond::eq(
                    Val::proj(Val::step(StepField::Subject), ProjField::IsWeakness),
                    Val::lit_bool(false),
                ),
            ])
        );
        match &ward.effects.steps[0] {
            EffIr::Then { before, then } => {
                assert_eq!(before.group.len(), 1);
                assert_eq!(then.group.len(), 1);
                match &before.group[0] {
                    EffIr::Flow { flow_id, .. } => assert_eq!(flow_id, "seq.interrupt.cancel"),
                    other => panic!("expected cancel flow in before group, got {other:?}"),
                }
                match &then.group[0] {
                    EffIr::Flow { flow_id, .. } => assert_eq!(flow_id, "seq.effect.deal"),
                    other => panic!("expected horror flow in then group, got {other:?}"),
                }
            }
            other => panic!("expected then SeqGroups, got {other:?}"),
        }

        let cunning = load_ability_json(CUNNING_DISTRACTION_01578_PLAY_JSON).expect("01578");
        assert_eq!(cunning.action_type, Some(ActionTypeIr::Evade));
        assert!(
            cunning.effects.steps.iter().all(|s| !matches!(
                s,
                EffIr::Flow { flow_id, .. } if flow_id == "seq.action.evade"
            )),
            "01578 must not nest default evasion attempt"
        );
        assert!(
            cunning.effects.steps.iter().all(|s| !matches!(s, EffIr::Ask { .. })),
            "01578 silence-eats attempt → no Ask / no engaged evade candidates"
        );
        match &cunning.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.effect.evade");
                assert_eq!(env.get("mode"), Some(&EnvValue::Str("automatic".into())));
                assert!(
                    !env.contains_key("target"),
                    "01578 evade must use env.enemy not env.target"
                );
                assert_eq!(
                    env.get("enemy"),
                    Some(&EnvValue::Val(Val::each_in(SetSpec::keyed_at(
                        Val::location_of(Val::entity(EntityRef::Controller))
                    ))))
                );
            }
            other => panic!("expected effect.evade flow, got {other:?}"),
        }

        let evils = load_ability_json(ANCIENT_EVILS_01166_REVELATION_JSON).expect("01166");
        assert_eq!(evils.effects.steps.len(), 1);
        match &evils.effects.steps[0] {
            EffIr::Then { before, then } => {
                match before.group.as_slice() {
                    [EffIr::Flow { flow_id, env, .. }] => {
                        assert_eq!(flow_id, "seq.effect.place_doom");
                        assert_eq!(
                            env.get("target"),
                            Some(&EnvValue::Str("current_agenda".into()))
                        );
                        assert!(
                            !env.contains_key("may_advance"),
                            "01166 must not use fake place_doom may_advance env sugar"
                        );
                    }
                    other => panic!("expected place_doom before, got {other:?}"),
                }
                match then.group.as_slice() {
                    [EffIr::Flow { flow_id, env, .. }] => {
                        assert_eq!(flow_id, "seq.agenda.advance");
                        assert!(env.is_empty(), "agenda.advance IR needs no env");
                    }
                    other => panic!("expected agenda.advance then, got {other:?}"),
                }
            }
            other => panic!("expected Then place→advance, got {other:?}"),
        }

        let hands = load_ability_json(GRASPING_HANDS_01162_REVELATION_JSON).expect("01162");
        match &hands.effects.steps[0] {
            EffIr::Flow { env, inserts, .. } => {
                assert_eq!(env.get("skill"), Some(&EnvValue::Str("agility".into())));
                assert!(!env.contains_key("st7_plan"));
                let body = apply_if_then(inserts);
                match body {
                    EffIr::Flow { flow_id, env, .. } => {
                        assert_eq!(flow_id, "seq.effect.deal");
                        assert_eq!(
                            env.get("amount"),
                            Some(&EnvValue::Val(Val::step(StepField::FailBy)))
                        );
                    }
                    other => panic!("expected damage flow, got {other:?}"),
                }
            }
            other => panic!("expected skill_test flow, got {other:?}"),
        }
        let hands_st7 = load_eff_json(GRASPING_HANDS_01162_ST7_FAIL_BY_EACH_JSON).expect("st7");
        match &hands_st7.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.effect.deal");
                assert_eq!(
                    env.get("amount"),
                    Some(&EnvValue::Val(Val::step(StepField::FailBy)))
                );
            }
            other => panic!("expected damage flow, got {other:?}"),
        }

        let rotting = load_ability_json(ROTTING_REMAINS_01163_REVELATION_JSON).expect("01163");
        match &rotting.effects.steps[0] {
            EffIr::Flow { env, inserts, .. } => {
                assert_eq!(env.get("skill"), Some(&EnvValue::Str("willpower".into())));
                assert!(!env.contains_key("st7_plan"));
                let body = apply_if_then(inserts);
                match body {
                    EffIr::Flow { flow_id, env, .. } => {
                        assert_eq!(flow_id, "seq.effect.deal");
                        assert_eq!(
                            env.get("amount"),
                            Some(&EnvValue::Val(Val::step(StepField::FailBy)))
                        );
                    }
                    other => panic!("expected horror flow, got {other:?}"),
                }
            }
            other => panic!("expected skill_test flow, got {other:?}"),
        }
        let rotting_st7 = load_eff_json(ROTTING_REMAINS_01163_ST7_FAIL_BY_EACH_JSON).expect("st7");
        match &rotting_st7.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.effect.deal");
                assert_eq!(
                    env.get("amount"),
                    Some(&EnvValue::Val(Val::step(StepField::FailBy)))
                );
            }
            other => panic!("expected horror flow, got {other:?}"),
        }

        let woods = load_ability_json(ARKHAM_WOODS_01155_ACTION_JSON).expect("01155");
        assert!(matches!(
            woods.limit,
            LimitIr::OncePer {
                once_per: LimitPeriod::Turn
            }
        ));
        match &woods.effects.steps[0] {
            EffIr::Ask { candidates, .. } => match candidates {
                CandidatesIr::Options(opts) => {
                    assert_eq!(opts, &["damage".to_string(), "horror".to_string()])
                }
                other => panic!("expected options, got {other:?}"),
            },
            other => panic!("expected ask, got {other:?}"),
        }

        for json in [
            BACKSTAB_01551_PLAY_JSON,
            LOOK_WHAT_I_FOUND_01579_PLAY_JSON,
            PARANOIA_01597_REVELATION_JSON,
            DODGE_01523_PLAY_JSON,
            WARD_OF_PROTECTION_01565_PLAY_JSON,
            CUNNING_DISTRACTION_01578_PLAY_JSON,
            ANCIENT_EVILS_01166_REVELATION_JSON,
            GRASPING_HANDS_01162_REVELATION_JSON,
            ROTTING_REMAINS_01163_REVELATION_JSON,
            ARKHAM_WOODS_01155_ACTION_JSON,
        ] {
            let spec = load_ability_json(json).unwrap();
            let again = serde_json::to_string(&spec).unwrap();
            assert_eq!(load_ability_json(&again).unwrap(), spec);
        }
        for json in [
            GRASPING_HANDS_01162_ST7_FAIL_BY_EACH_JSON,
            ROTTING_REMAINS_01163_ST7_FAIL_BY_EACH_JSON,
        ] {
            let eff = load_eff_json(json).unwrap();
            let again = serde_json::to_string(&eff).unwrap();
            assert_eq!(load_eff_json(&again).unwrap(), eff);
        }
    }

    #[test]
    fn rcore_r4_weapons_allies_signature_load() {
        let auto = load_ability_json(AUTOMATIC_45_01516_ACTION_JSON).expect("01516");
        assert_eq!(auto.action_type, Some(ActionTypeIr::Fight));
        match &auto.effects.steps[0] {
            EffIr::Ask { cont, .. } => match cont.as_ref() {
                EffIr::Flow {
                    env, inserts, ..
                } => {
                    let begin = skill_test_insert_body(inserts, SkillTestInsertAt::AfterSt1Frame);
                    assert!(env.get("skill_modifier").is_none());
                    assert_eq!(env.get("test_kind"), Some(&EnvValue::Str("attack".into())));
                    let begin = begin.as_ref().expect("01516 begin FoldStats");
                    assert_eq!(begin.steps.len(), 2);
                    assert!(skill_test_insert_body(inserts, SkillTestInsertAt::InSt7Batch).is_some());
                }
                other => panic!("expected skill_test, got {other:?}"),
            },
            other => panic!("expected ask, got {other:?}"),
        }
        assert_eq!(
            auto.costs,
            PayBody::one(pay_spend_token("ammo", 1))
        );

        let knife = load_ability_json(KNIFE_01586_ACTION_JSON).expect("01586a");
        assert_eq!(knife.action_type, Some(ActionTypeIr::Fight));
        match &knife.effects.steps[0] {
            EffIr::Ask { cont, .. } => match cont.as_ref() {
                EffIr::Flow {
                    env, inserts, ..
                } => {
                    let begin = skill_test_insert_body(inserts, SkillTestInsertAt::AfterSt1Frame);
                    assert!(env.get("skill_modifier").is_none());
                    assert_eq!(begin.as_ref().expect("on_begin").steps.len(), 1);
                    assert!(skill_test_insert_body(inserts, SkillTestInsertAt::InSt7Batch).is_some());
                }
                other => panic!("expected skill_test, got {other:?}"),
            },
            other => panic!("expected ask, got {other:?}"),
        }
        let knife_d = load_ability_json(KNIFE_01586_ACTION_DISCARD_JSON).expect("01586b");
        assert_eq!(knife_d.action_type, Some(ActionTypeIr::Fight));
        assert!(knife_d.costs.steps().contains(&pay_discard_source()));
        match &knife_d.effects.steps[0] {
            EffIr::Ask { cont, .. } => match cont.as_ref() {
                EffIr::Flow {
                    env, inserts, ..
                } => {
                    let begin = skill_test_insert_body(inserts, SkillTestInsertAt::AfterSt1Frame);
                    assert!(env.get("skill_modifier").is_none());
                    assert_eq!(begin.as_ref().expect("on_begin").steps.len(), 2);
                    assert!(skill_test_insert_body(inserts, SkillTestInsertAt::InSt7Batch).is_some());
                }
                other => panic!("expected skill_test, got {other:?}"),
            },
            other => panic!("expected ask, got {other:?}"),
        }

        let light = load_ability_json(FLASHLIGHT_01587_ACTION_JSON).expect("01587");
        assert_eq!(light.action_type, Some(ActionTypeIr::Investigate));
        let controller_loc =
            EnvValue::Val(Val::location_of(Val::entity(EntityRef::Controller)));
        match &light.effects.steps[0] {
            EffIr::Flow {
                env, inserts, ..
            } => {
                let begin = skill_test_insert_body(inserts, SkillTestInsertAt::AfterSt1Frame);
                assert_eq!(
                    env.get("test_kind"),
                    Some(&EnvValue::Str("investigation".into()))
                );
                assert!(env.get("shroud_modifier").is_none());
                assert_eq!(env.get("location"), Some(&controller_loc));
                let begin = begin.as_ref().expect("begin shroud Fold");
                match &begin.steps[0] {
                    EffIr::Flow { flow_id, env, .. } => {
                        assert_eq!(flow_id, "seq.effect.register");
                        assert_eq!(env.get("bearer"), Some(&controller_loc));
                        assert_eq!(
                            env.get("stat"),
                            Some(&EnvValue::Str("shroud".into()))
                        );
                        assert_eq!(env.get("op"), Some(&EnvValue::Str("sub".into())));
                        assert_eq!(env.get("value"), Some(&EnvValue::Int(2)));
                        assert_eq!(
                            env.get("duration"),
                            Some(&EnvValue::Str("this_skill_test".into()))
                        );
                    }
                    other => panic!("expected register Fold begin, got {other:?}"),
                }
                let success = apply_if_then(inserts);
                match success {
                    EffIr::Flow { flow_id, env, .. } => {
                        assert_eq!(flow_id, "seq.effect.discover_clue");
                        assert_eq!(env.get("location"), Some(&controller_loc));
                    }
                    other => panic!("expected discover_clue, got {other:?}"),
                }
            }
            other => panic!("expected investigation skill_test, got {other:?}"),
        }

        let cop_const = load_ability_json(BEAT_COP_01518_CONSTANT_JSON).expect("01518 constant");
        assert_eq!(cop_const.ability_kind, AbilityKind::Constant);
        assert!(cop_const.costs.steps().is_empty());
        match &cop_const.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.effect.register");
                assert_eq!(env.get("lifetime"), Some(&EnvValue::Str("while_in_play".into())));
                assert_eq!(env.get("stat"), Some(&EnvValue::Str("skill_combat".into())));
                assert_eq!(env.get("op"), Some(&EnvValue::Str("add".into())));
                assert_eq!(env.get("value"), Some(&EnvValue::Int(1)));
                assert_eq!(
                    env.get("bearer"),
                    Some(&EnvValue::Str("controller".into()))
                );
            }
            other => panic!("expected register FoldStat, got {other:?}"),
        }

        let cop = load_ability_json(BEAT_COP_01518_FREE_JSON).expect("01518 free");
        assert_eq!(cop.ability_kind, AbilityKind::Free);
        assert_eq!(cop.costs, PayBody::one(pay_discard_source()));
        match &cop.effects.steps[0] {
            EffIr::Ask { candidates, .. } => match candidates {
                CandidatesIr::Filter(f) => {
                    assert_eq!(f.entity, FilterEntity::Enemy);
                    assert_eq!(
                        f.at.as_ref(),
                        Some(&Val::location_of(Val::entity(EntityRef::Controller)))
                    );
                }
                other => panic!("expected filter, got {other:?}"),
            },
            other => panic!("expected ask, got {other:?}"),
        }

        let cat = load_ability_json(STRAY_CAT_01576_FREE_JSON).expect("01576");
        assert_eq!(cat.costs, PayBody::one(pay_discard_source()));
        match &cat.effects.steps[0] {
            EffIr::Ask { cont, candidates, .. } => {
                match candidates {
                    CandidatesIr::Filter(f) => {
                        let traits = f.traits.as_ref().expect("traits polarity");
                        assert_eq!(traits.none_list(), &["Elite".to_string()]);
                    }
                    other => panic!("expected filter, got {other:?}"),
                }
                match cont.as_ref() {
                    EffIr::Flow { flow_id, env, .. } => {
                        assert_eq!(flow_id, "seq.effect.evade");
                        assert_eq!(env.get("mode"), Some(&EnvValue::Str("automatic".into())));
                    }
                    other => panic!("expected evade, got {other:?}"),
                }
            }
            other => panic!("expected ask, got {other:?}"),
        }

        let milan_c = load_ability_json(DR_MILAN_01533_CONSTANT_JSON).expect("01533 constant");
        assert_eq!(milan_c.ability_kind, AbilityKind::Constant);
        match &milan_c.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.effect.register");
                assert_eq!(
                    env.get("stat"),
                    Some(&EnvValue::Str("skill_intellect".into()))
                );
                assert_eq!(env.get("lifetime"), Some(&EnvValue::Str("while_in_play".into())));
            }
            other => panic!("expected intellect FoldStat, got {other:?}"),
        }

        let milan = load_ability_json(DR_MILAN_01533_REACTION_JSON).expect("01533");
        assert_eq!(milan.hook.flow_id, "seq.skill_test.st_6_determine");
        assert_eq!(milan.hook.slot, HookSlot::After);
        assert_eq!(
            milan.condition.normalize(),
            Cond::all(vec![
                Cond::Tagged(CondTagged::Success(true)),
                Cond::Tagged(CondTagged::TestKind(TestKind::Investigation)),
                Cond::Tagged(CondTagged::PerformingIs(EntityRef::Controller)),
            ])
        );

        let dog = load_ability_json(GUARD_DOG_01521_REACTION_JSON).expect("01521");
        assert_eq!(dog.hook.flow_id, "seq.effect.deal");
        assert_eq!(dog.hook.slot, HookSlot::Simultaneous);
        assert_eq!(
            dog.condition.normalize(),
            Cond::all(vec![
                Cond::includes(
                    Val::step(StepField::Subjects),
                    Val::entity(EntityRef::Source),
                ),
                Cond::eq(
                    Val::step(StepField::CausingFlow),
                    Val::lit_str("seq.enemy.attack"),
                ),
                Cond::Tagged(CondTagged::Cmp {
                    left: Val::step(StepField::Damage),
                    op: CmpOp::Gt,
                    right: Val::lit_int(0),
                }),
            ])
        );
        match &dog.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.effect.deal");
                assert_eq!(
                    env.get("target"),
                    Some(&EnvValue::Val(Val::causing(
                        "seq.enemy.attack",
                        StepField::Subject
                    )))
                );
                assert!(env.get("enemy").is_none());
                assert!(env.get("investigator").is_none());
            }
            other => panic!("expected take_damage to causing.land+subject, got {other:?}"),
        }

        let dark = load_ability_json(DARK_MEMORY_01513_PLAY_JSON).expect("01513");
        match &dark.effects.steps[0] {
            EffIr::Then { before, then } => {
                match before.group.as_slice() {
                    [EffIr::Flow { flow_id, env, .. }] => {
                        assert_eq!(flow_id, "seq.effect.place_doom");
                        assert_eq!(
                            env.get("target"),
                            Some(&EnvValue::Str("current_agenda".into()))
                        );
                    }
                    other => panic!("expected place_doom before, got {other:?}"),
                }
                match then.group.as_slice() {
                    [EffIr::Flow { flow_id, env, .. }] => {
                        assert_eq!(flow_id, "seq.agenda.advance");
                        assert!(env.is_empty());
                    }
                    other => panic!("expected agenda.advance then, got {other:?}"),
                }
            }
            other => panic!("expected Then place→advance, got {other:?}"),
        }

        let dark_forced = load_ability_json(DARK_MEMORY_01513_FORCED_JSON).expect("01513 forced");
        assert_eq!(dark_forced.ability_kind, AbilityKind::Forced);
        assert_eq!(dark_forced.active_zone, Some(ActiveZoneIr::Hand));
        assert_eq!(dark_forced.hook.flow_id, "seq.turn.end");
        assert_eq!(dark_forced.hook.slot, HookSlot::Simultaneous);
        assert!(matches!(&dark_forced.effects.steps[0], EffIr::And { .. }));

        for json in [
            AUTOMATIC_45_01516_ACTION_JSON,
            KNIFE_01586_ACTION_JSON,
            KNIFE_01586_ACTION_DISCARD_JSON,
            FLASHLIGHT_01587_ACTION_JSON,
            BEAT_COP_01518_CONSTANT_JSON,
            BEAT_COP_01518_FREE_JSON,
            STRAY_CAT_01576_FREE_JSON,
            DR_MILAN_01533_CONSTANT_JSON,
            DR_MILAN_01533_REACTION_JSON,
            GUARD_DOG_01521_REACTION_JSON,
            DARK_MEMORY_01513_PLAY_JSON,
            DARK_MEMORY_01513_FORCED_JSON,
        ] {
            let spec = load_ability_json(json).unwrap();
            let again = serde_json::to_string(&spec).unwrap();
            assert_eq!(load_ability_json(&again).unwrap(), spec);
        }
    }

    #[test]
    fn rcore_r5_replacement_cards_load() {
        let first = load_ability_json(FIRST_AID_01683_ACTION_JSON).expect("01683");
        assert_eq!(
            first.costs,
            PayBody::one(pay_spend_token("supply", 1))
        );
        match &first.effects.steps[0] {
            EffIr::Ask { cont, candidates, .. } => {
                match candidates {
                    CandidatesIr::AnyOf(filters) => {
                        assert_eq!(filters.len(), 2);
                        assert_eq!(filters[0].entity, FilterEntity::Investigator);
                        assert_eq!(filters[1].entity, FilterEntity::Card);
                        assert_eq!(
                            filters[1].traits.as_ref().expect("Ally trait").all_list(),
                            &["Ally".to_string()]
                        );
                    }
                    other => panic!("expected any_of, got {other:?}"),
                }
                match cont.as_ref() {
                    EffIr::And { left, right } => {
                        match &left.group[0] {
                            EffIr::Flow { flow_id, env, .. } => {
                                assert_eq!(flow_id, "seq.effect.heal");
                                assert_eq!(env.get("kind"), Some(&EnvValue::Str("damage".into())));
                            }
                            other => panic!("expected heal damage, got {other:?}"),
                        }
                        match &right.group[0] {
                            EffIr::Flow { flow_id, env, .. } => {
                                assert_eq!(flow_id, "seq.effect.heal");
                                assert_eq!(env.get("kind"), Some(&EnvValue::Str("horror".into())));
                            }
                            other => panic!("expected heal horror, got {other:?}"),
                        }
                    }
                    other => panic!("expected and heals, got {other:?}"),
                }
            }
            other => panic!("expected ask, got {other:?}"),
        }

        let worse = load_ability_json(IVE_HAD_WORSE_01684_PLAY_JSON).expect("01684");
        assert_eq!(worse.play_form, PlayForm::FastTiming);
        assert_eq!(worse.hook.flow_id, "seq.effect.deal");
        assert_eq!(worse.hook.slot, HookSlot::Simultaneous);
        match &worse.effects.steps[0] {
            EffIr::Then { before, then } => {
                match &before.group[0] {
                    EffIr::Ask {
                        ask_id,
                        kind,
                        bind_key,
                        candidates,
                        max_total,
                        cont,
                        ..
                    } => {
                        assert_eq!(ask_id, "01684:cancel_assign");
                        assert_eq!(kind, "assign_amount");
                        assert_eq!(bind_key, "cancel_shares");
                        assert_eq!(*max_total, Some(5));
                        match candidates {
                            CandidatesIr::Filter(f) => {
                                assert_eq!(f.entity, FilterEntity::AmountLeg);
                                assert_eq!(
                                    f.r#in.as_ref(),
                                    Some(&Val::step(StepField::Legs))
                                );
                                assert_eq!(
                                    f.controlled_by.as_ref(),
                                    Some(&Val::entity(EntityRef::Controller))
                                );
                            }
                            other => panic!(
                                "01684 PI universe must be amount_leg in step.legs (assigned amounts), got {other:?}"
                            ),
                        }
                        match cont.as_ref() {
                            EffIr::Flow { flow_id, env, .. } => {
                                assert_eq!(flow_id, "seq.effect.cancel_damage_horror");
                                assert_eq!(
                                    env.get("amount_plan"),
                                    Some(&EnvValue::Str("memory:cancel_shares".into()))
                                );
                                assert!(
                                    !env.contains_key("max_total"),
                                    "up to 5 is Ask.max_total, not cancel_damage_horror env"
                                );
                                assert_eq!(
                                    env.get("bind_cancelled"),
                                    Some(&EnvValue::Str("cancelled_amount".into()))
                                );
                                assert!(
                                    !env.contains_key("legs"),
                                    "cancel_damage_horror reads current-frame assigned legs; ban env legs copy"
                                );
                                assert!(
                                    !env.contains_key("target_kind"),
                                    "cancel_damage_horror is not interrupt.cancel; ban target_kind"
                                );
                                assert!(
                                    !env.contains_key("target"),
                                    "cancel_damage_horror uses assigned legs, not target: controller"
                                );
                                assert!(
                                    !env.contains_key("effect_shape"),
                                    "PI is Ask assign_amount; ban effect_shape sugar on cancel_damage_horror"
                                );
                                assert!(
                                    !env.contains_key("max_amount"),
                                    "ban max_amount sugar burying Assign PI"
                                );
                                assert!(
                                    !env.contains_key("inner"),
                                    "translation must not nest reduce unwrap"
                                );
                            }
                            other => panic!("expected cancel settle cont, got {other:?}"),
                        }
                    }
                    EffIr::Flow { env, .. } if env.contains_key("effect_shape") => {
                        panic!("PI must not be swallowed as effect_shape on cancel")
                    }
                    other => panic!("expected explicit Ask assign_amount PI, got {other:?}"),
                }
                match &then.group[0] {
                    EffIr::Flow { flow_id, env, .. } => {
                        assert_eq!(flow_id, "seq.effect.gain_resource");
                        assert_eq!(
                            env.get("amount_plan"),
                            Some(&EnvValue::Str("memory:cancelled_amount".into()))
                        );
                    }
                    other => panic!("expected gain, got {other:?}"),
                }
            }
            other => panic!("expected printed Then (gain), got {other:?}"),
        }

        let seek = load_ability_json(SEEKING_ANSWERS_01685_PLAY_JSON).expect("01685");
        assert_eq!(seek.action_type, Some(ActionTypeIr::Investigate));
        match &seek.effects.steps[0] {
            EffIr::Flow { env, inserts, .. } => {
                assert!(!env.contains_key("st7_plan"));
                assert_eq!(
                    env.get("test_kind"),
                    Some(&EnvValue::Str("investigation".into()))
                );
                assert_eq!(
                    env.get("location"),
                    Some(&EnvValue::Val(Val::location_of(Val::entity(
                        EntityRef::Controller
                    ))))
                );
                assert!(skill_test_insert_body(inserts, SkillTestInsertAt::InSt7Batch).is_some());
            }
            other => panic!("expected investigation skill_test, got {other:?}"),
        }
        let seek_st7 =
            load_eff_json(SEEKING_ANSWERS_01685_ST7_ON_SUCCESS_JSON).expect("01685 st7");
        match &seek_st7.steps[0] {
            EffIr::Ask {
                ask_id,
                kind,
                bind_key,
                candidates,
                max_total,
                cont,
                ..
            } => {
                assert_eq!(ask_id, "01685:clue_assign");
                assert_eq!(kind, "assign_amount");
                assert_eq!(bind_key, "clue_shares");
                assert_eq!(*max_total, Some(2));
                assert!(matches!(candidates, CandidatesIr::AnyOf(fs) if fs.len() == 2));
                match cont.as_ref() {
                    EffIr::Flow { flow_id, env, .. } => {
                        assert_eq!(flow_id, "seq.replace.instead");
                        assert_eq!(
                            env.get("amount_plan"),
                            Some(&EnvValue::Str("memory:clue_shares".into()))
                        );
                        assert!(!env.contains_key("location"));
                        assert!(!env.contains_key("amount"));
                    }
                    other => panic!("expected instead-discover shares, got {other:?}"),
                }
            }
            other => panic!("expected assign_amount Ask, got {other:?}"),
        }

        let picks = load_ability_json(LOCKPICKS_01687_ACTION_JSON).expect("01687");
        assert_eq!(picks.action_type, Some(ActionTypeIr::Investigate));
        assert_eq!(picks.costs, PayBody::one(pay_exhaust_source()));
        match &picks.effects.steps[0] {
            EffIr::Flow {
                env,
                inserts,
                ..
            } => {
                let begin = skill_test_insert_body(inserts, SkillTestInsertAt::AfterSt1Frame);
                let determine = skill_test_insert_body(inserts, SkillTestInsertAt::AfterSt6AfterWindow);
                assert!(env.get("skill_add_characteristic").is_none());
                assert_eq!(
                    env.get("location"),
                    Some(&EnvValue::Val(Val::location_of(Val::entity(
                        EntityRef::Controller
                    ))))
                );
                let begin = begin.as_ref().expect("01687 on_begin");
                match &begin.steps[0] {
                    EffIr::Flow { flow_id, env, .. } => {
                        assert_eq!(flow_id, "seq.effect.register");
                        assert_eq!(
                            env.get("value_bind"),
                            Some(&EnvValue::Str("skill_agility".into()))
                        );
                        assert!(!env.contains_key("value"));
                    }
                    other => panic!("expected register Fold begin, got {other:?}"),
                }
                assert!(skill_test_insert_body(inserts, SkillTestInsertAt::InSt7Batch).is_some());
                assert!(skill_test_insert_body(inserts, SkillTestInsertAt::BeforeSt8).is_none());
                assert!(determine.is_some());
            }
            other => panic!("expected investigation skill_test, got {other:?}"),
        }
        let picks_st6 = load_eff_json(LOCKPICKS_01687_ST6_ON_DETERMINE_JSON).expect("01687 st6");
        match &picks_st6.steps[0] {
            EffIr::If { pred, then, .. } => {
                assert_eq!(
                    pred.normalize(),
                    Cond::Tagged(CondTagged::Not(Box::new(Cond::Tagged(CondTagged::Cmp {
                        left: Val::step(StepField::SucceedBy),
                        op: CmpOp::Ge,
                        right: Val::lit_int(2),
                    }))))
                );
                match then.as_ref() {
                    EffIr::Flow { flow_id, .. } => {
                        assert_eq!(flow_id, "seq.effect.remove_token");
                    }
                    other => panic!("expected remove_token, got {other:?}"),
                }
            }
            other => panic!("expected if, got {other:?}"),
        }

        let derringer = load_ability_json(DERRINGER_41_01688_ACTION_JSON).expect("01688");
        assert_eq!(derringer.action_type, Some(ActionTypeIr::Fight));
        assert_eq!(
            derringer.costs,
            PayBody::one(pay_spend_token("ammo", 1))
        );
        match &derringer.effects.steps[0] {
            EffIr::Ask {
                cont,
                ..
            } => {
                match cont.as_ref() {
                    EffIr::Flow {
                        env, inserts, ..
                    } => {
                        let begin = skill_test_insert_body(inserts, SkillTestInsertAt::AfterSt1Frame);
                        assert!(env.get("skill_modifier").is_none());
                        assert!(env.get("damage_bonus").is_none());
                        assert!(env.get("damage_bonus_gate").is_none());
                        assert_eq!(
                            env.get("test_kind"),
                            Some(&EnvValue::Str("attack".into()))
                        );
                        assert_eq!(
                            env.get("enemy"),
                            Some(&EnvValue::Str("memory:picked_enemy".into()))
                        );
                        assert!(begin.is_some());
                        match apply_if_then(inserts) {
                            EffIr::Seq(steps) => assert_eq!(steps.len(), 3),
                            other => panic!("expected 01688 apply success seq, got {other:?}"),
                        }
                    }
                    other => panic!("expected skill_test under Ask, got {other:?}"),
                }
            }
            other => panic!("expected Ask wrapping attack skill_test, got {other:?}"),
        }
        let d_st7 =
            load_eff_json(DERRINGER_41_01688_ST7_ON_SUCCESS_JSON).expect("01688 st7");
        assert_eq!(d_st7.steps.len(), 3);

        let rite = load_ability_json(RITE_OF_SEEKING_01689_ACTION_JSON).expect("01689");
        assert_eq!(rite.action_type, Some(ActionTypeIr::Investigate));
        match &rite.effects.steps[0] {
            EffIr::Flow {
                env, inserts, ..
            } => {
                let begin = skill_test_insert_body(inserts, SkillTestInsertAt::AfterSt1Frame);
                assert_eq!(env.get("skill"), Some(&EnvValue::Str("willpower".into())));
                assert!(env.get("skill_modifier").is_none());
                assert_eq!(
                    env.get("location"),
                    Some(&EnvValue::Val(Val::location_of(Val::entity(
                        EntityRef::Controller
                    ))))
                );
                assert_eq!(begin.as_ref().expect("on_begin").steps.len(), 2);
                assert!(skill_test_insert_body(inserts, SkillTestInsertAt::InSt7Batch).is_some());
            }
            other => panic!("expected investigation skill_test, got {other:?}"),
        }
        assert!(matches!(
            &load_eff_json(RITE_OF_SEEKING_01689_ST7_ON_SUCCESS_JSON)
                .unwrap()
                .steps[0],
            EffIr::Flow { flow_id, .. } if flow_id == "seq.effect.discover_clue"
        ));

        let aquinnah = load_ability_json(AQUINNAH_01691_REACTION_JSON).expect("01691");
        assert_eq!(aquinnah.hook.flow_id, "seq.enemy.attack");
        assert_eq!(aquinnah.hook.slot, HookSlot::Simultaneous);
        assert!(aquinnah.costs.steps().iter().any(|c| c == &pay_exhaust_source()));
        match &aquinnah.effects.steps[0] {
            EffIr::Ask { cont, .. } => match cont.as_ref() {
                EffIr::Flow { flow_id, .. } => assert_eq!(flow_id, "seq.replace.instead"),
                other => panic!("expected replace.instead, got {other:?}"),
            },
            other => panic!("expected ask divert, got {other:?}"),
        }

        let euca = load_ability_json(EUCATASTROPHE_01692_PLAY_JSON).expect("01692");
        assert_eq!(euca.hook.flow_id, "seq.skill_test.st_3_reveal");
        assert_eq!(euca.hook.slot, HookSlot::Simultaneous);
        match &euca.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.interrupt.cancel");
                assert_eq!(
                    env.get("treat_as"),
                    Some(&EnvValue::Str("elder_sign".into()))
                );
            }
            other => panic!("expected cancel token, got {other:?}"),
        }

        for json in [
            FIRST_AID_01683_ACTION_JSON,
            IVE_HAD_WORSE_01684_PLAY_JSON,
            SEEKING_ANSWERS_01685_PLAY_JSON,
            LOCKPICKS_01687_ACTION_JSON,
            DERRINGER_41_01688_ACTION_JSON,
            RITE_OF_SEEKING_01689_ACTION_JSON,
            AQUINNAH_01691_REACTION_JSON,
            EUCATASTROPHE_01692_PLAY_JSON,
        ] {
            let spec = load_ability_json(json).unwrap();
            let again = serde_json::to_string(&spec).unwrap();
            assert_eq!(load_ability_json(&again).unwrap(), spec);
        }
    }

    #[test]
    fn rcore_r6_notz_encounter_continuation_load() {
        for (json, id) in [
            (PARLOR_01115_ACTION_JSON, "01115"),
            (PREDATOR_OR_PREY_01121A_ACTION_JSON, "01121a"),
            (TIME_IS_RUNNING_SHORT_01122_ACTION_JSON, "01122"),
            (MAIN_PATH_01149_ACTION_JSON, "01149"),
        ] {
            let spec = load_ability_json(json).unwrap_or_else(|e| panic!("{id}: {e}"));
            assert_eq!(spec.action_type, Some(ActionTypeIr::Resign));
            match &spec.effects.steps[0] {
                EffIr::Flow { flow_id, env, .. } => {
                    assert_eq!(flow_id, "seq.effect.resign");
                    assert_eq!(
                        env.get("investigator"),
                        Some(&EnvValue::Str("triggerer".into()))
                    );
                }
                other => panic!("{id}: expected resign, got {other:?}"),
            }
        }

        let house = load_ability_json(YOUR_HOUSE_01124_ACTION_JSON).expect("01124");
        assert!(matches!(
            house.limit,
            LimitIr::OncePer {
                once_per: LimitPeriod::Turn
            }
        ));
        match &house.effects.steps[0] {
            EffIr::And { left, right } => {
                assert!(matches!(
                    &left.group[0],
                    EffIr::Flow { flow_id, .. } if flow_id == "seq.draw.investigator"
                ));
                assert!(matches!(
                    &right.group[0],
                    EffIr::Flow { flow_id, .. } if flow_id == "seq.effect.gain_resource"
                ));
            }
            other => panic!("expected and, got {other:?}"),
        }

        let north = load_ability_json(NORTHSIDE_01134_ACTION_JSON).expect("01134");
        assert!(matches!(
            north.limit,
            LimitIr::GroupOncePer {
                group_once_per: LimitPeriod::Game
            }
        ));
        assert_eq!(
            north.costs,
            PayBody::one({
                let mut env = BTreeMap::new();
                env.insert("amount".into(), EnvValue::Int(5));
                env.insert(
                    "investigator".into(),
                    EnvValue::Str("triggerer".into()),
                );
                EffIr::Flow {
                    flow_id: "seq.effect.spend_resources".into(),
                    env,
                    inserts: Vec::new(),
                }
            })
        );
        match &north.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.effect.gain_clue");
                assert_eq!(env.get("amount"), Some(&EnvValue::Int(2)));
            }
            other => panic!("expected gain_clue, got {other:?}"),
        }

        let hunt = load_ability_json(HUNTING_SHADOW_01135_REVELATION_JSON).expect("01135");
        match &hunt.effects.steps[0] {
            EffIr::Ask { kind, .. } => assert_eq!(kind, "choose_branch"),
            other => panic!("expected ask, got {other:?}"),
        }

        let false_lead = load_ability_json(FALSE_LEAD_01136_REVELATION_JSON).expect("01136");
        match &false_lead.effects.steps[0] {
            EffIr::If { then, else_branch, .. } => {
                assert!(matches!(
                    then.as_ref(),
                    EffIr::Flow { flow_id, .. } if flow_id == "seq.effect.register"
                ));
                match else_branch.as_ref() {
                    EffIr::Flow { env, .. } => {
                assert_eq!(env.get("skill"), Some(&EnvValue::Str("intellect".into())));
                    }
                    other => panic!("expected skill_test, got {other:?}"),
                }
            }
            other => panic!("expected if, got {other:?}"),
        }
        assert!(matches!(
            &load_eff_json(FALSE_LEAD_01136_ST7_FAIL_BY_EACH_JSON)
                .unwrap()
                .steps[0],
            EffIr::Flow { flow_id, .. } if flow_id == "seq.effect.place_clue"
        ));

        let woods = load_ability_json(ARKHAM_WOODS_01150_FORCED_JSON).expect("01150");
        assert_eq!(woods.hook.flow_id, "seq.effect.move");
        match &woods.effects.steps[0] {
            EffIr::Flow { env, inserts, .. } => {
                assert_eq!(env.get("skill"), Some(&EnvValue::Str("willpower".into())));
                assert_eq!(env.get("difficulty"), Some(&EnvValue::Int(4)));
                assert!(skill_test_insert_body(inserts, SkillTestInsertAt::InSt7Batch).is_some());
            }
            other => panic!("expected skill_test, got {other:?}"),
        }
        let woods_st7 = load_eff_json(ARKHAM_WOODS_01150_ST7_ON_FAIL_JSON).expect("01150 st7");
        assert!(matches!(&woods_st7.steps[0], EffIr::And { .. }));

        let grave = load_ability_json(GRAVEYARD_01133_FORCED_JSON).expect("01133");
        match &grave.effects.steps[0] {
            EffIr::Flow { env, inserts, .. } => {
                assert_eq!(env.get("difficulty"), Some(&EnvValue::Int(3)));
                assert!(skill_test_insert_body(inserts, SkillTestInsertAt::InSt7Batch).is_some());
            }
            other => panic!("expected skill_test, got {other:?}"),
        }
        let grave_st7 = load_eff_json(GRAVEYARD_01133_ST7_ON_FAIL_JSON).expect("01133 st7");
        assert!(matches!(&grave_st7.steps[0], EffIr::Ask { .. }));

        for json in [
            PARLOR_01115_ACTION_JSON,
            PREDATOR_OR_PREY_01121A_ACTION_JSON,
            TIME_IS_RUNNING_SHORT_01122_ACTION_JSON,
            MAIN_PATH_01149_ACTION_JSON,
            YOUR_HOUSE_01124_ACTION_JSON,
            NORTHSIDE_01134_ACTION_JSON,
            HUNTING_SHADOW_01135_REVELATION_JSON,
            FALSE_LEAD_01136_REVELATION_JSON,
            ARKHAM_WOODS_01150_FORCED_JSON,
            GRAVEYARD_01133_FORCED_JSON,
        ] {
            let spec = load_ability_json(json).unwrap();
            let again = serde_json::to_string(&spec).unwrap();
            assert_eq!(load_ability_json(&again).unwrap(), spec);
        }
    }

    #[test]
    fn rcore_r8_events_and_encounter_enemies_load() {
        let dyn_blast = load_ability_json(DYNAMITE_BLAST_01524_PLAY_JSON).expect("01524");
        match &dyn_blast.effects.steps[0] {
            EffIr::Ask { candidates, cont, .. } => {
                assert!(matches!(candidates, CandidatesIr::AnyOf(fs) if fs.len() == 2));
                assert!(matches!(cont.as_ref(), EffIr::And { .. }));
            }
            other => panic!("expected ask, got {other:?}"),
        }

        let lucky0 = load_ability_json(LUCKY_01580_PLAY_JSON).expect("01580");
        assert_eq!(lucky0.play_form, PlayForm::FastTiming);
        assert_eq!(lucky0.hook.flow_id, "seq.skill_test.st_6_determine");
        assert_eq!(lucky0.hook.slot, HookSlot::Simultaneous);

        let lucky2 = load_ability_json(LUCKY_01584_PLAY_JSON).expect("01584");
        assert_eq!(lucky2.effects.steps.len(), 2);

        let close = load_ability_json(CLOSE_CALL_01583_PLAY_JSON).expect("01583");
        assert_eq!(close.play_form, PlayForm::FastTiming);
        assert_eq!(close.hook.flow_id, "seq.effect.evade");
        assert_eq!(close.hook.slot, HookSlot::After);

        let peter = load_ability_json(PETER_WARREN_01139_ACTION_JSON).expect("01139");
        assert_eq!(peter.action_type, Some(ActionTypeIr::Parley));

        let victoria = load_ability_json(VICTORIA_DEVEREUX_01140_ACTION_JSON).expect("01140");
        assert_eq!(victoria.action_type, Some(ActionTypeIr::Parley));

        let woods51 = load_ability_json(ARKHAM_WOODS_01151_FORCED_JSON).expect("01151");
        assert_eq!(woods51.hook.flow_id, "seq.effect.move");
        assert_eq!(woods51.hook.slot, HookSlot::Simultaneous);

        for json in [
            DYNAMITE_BLAST_01524_PLAY_JSON,
            LUCKY_01580_PLAY_JSON,
            LUCKY_01584_PLAY_JSON,
            CLOSE_CALL_01583_PLAY_JSON,
            WOLF_MAN_DREW_01137_FORCED_JSON,
            PETER_WARREN_01139_ACTION_JSON,
            VICTORIA_DEVEREUX_01140_ACTION_JSON,
            RUTH_TURNER_01141_FORCED_JSON,
            ACOLYTE_01169_FORCED_JSON,
            GOAT_SPAWN_01180_FORCED_JSON,
            YOUNG_DEEP_ONE_01181_FORCED_JSON,
            ARKHAM_WOODS_01151_FORCED_JSON,
        ] {
            let spec = load_ability_json(json).unwrap();
            let again = serde_json::to_string(&spec).unwrap();
            assert_eq!(load_ability_json(&again).unwrap(), spec);
        }
    }


    #[test]
    fn rcore_r9_player_assets_and_weakness_enemies_load() {
        for json in [
            HOLY_ROSARY_01559_CONSTANT_JSON,
            PHYSICAL_TRAINING_01517_FREE_0_JSON,
            PHYSICAL_TRAINING_01517_FREE_1_JSON,
            HYPERAWARENESS_01534_FREE_0_JSON,
            HYPERAWARENESS_01534_FREE_1_JSON,
            HARD_KNOCKS_01549_FREE_0_JSON,
            HARD_KNOCKS_01549_FREE_1_JSON,
            ARCANE_STUDIES_01562_FREE_0_JSON,
            ARCANE_STUDIES_01562_FREE_1_JSON,
            DIG_DEEP_01577_FREE_0_JSON,
            DIG_DEEP_01577_FREE_1_JSON,
            BEAT_COP_01528_CONSTANT_JSON,
            BEAT_COP_01528_FREE_JSON,
            FIRST_AID_01519_ACTION_JSON,
            MAGNIFYING_GLASS_01530_CONSTANT_JSON,
            MAGNIFYING_GLASS_01540_CONSTANT_JSON,
            MAGNIFYING_GLASS_01540_FREE_JSON,
            SWITCHBLADE_01544_ACTION_JSON,
            DERRINGER_41_01547_ACTION_JSON,
            BURGLARY_01545_ACTION_JSON,
            AQUINNAH_01582_REACTION_JSON,
            POLICE_BADGE_01527_CONSTANT_JSON,
            POLICE_BADGE_01527_FREE_JSON,
            MEDICAL_TEXTS_01535_ACTION_JSON,
            FORBIDDEN_KNOWLEDGE_01558_FREE_JSON,
            SCAVENGING_01573_REACTION_JSON,
            MOB_ENFORCER_01601_ACTION_JSON,
            SILVER_TWILIGHT_ACOLYTE_01602_FORCED_JSON,
        ] {
            let spec = load_ability_json(json).unwrap();
            let again = serde_json::to_string(&spec).unwrap();
            assert_eq!(load_ability_json(&again).unwrap(), spec);
        }
    }


    #[test]
    fn agnes_elder_sign_uses_horror_value_bind() {
        let spec = load_ability_json(AGNES_BAKER_01504_ELDER_SIGN_JSON).expect("01504 elder");
        match &spec.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.effect.register");
                assert_eq!(
                    env.get("value_bind"),
                    Some(&EnvValue::Str("horror".into()))
                );
                assert!(!env.contains_key("value"));
            }
            other => panic!("expected register Fold, got {other:?}"),
        }
    }

    #[test]
    fn rcore_r10_skills_investigators_search_load() {
        for json in [
            VICIOUS_BLOW_01525_SKILL_JSON,
            DEDUCTION_01539_SKILL_JSON,
            OPPORTUNIST_01553_SKILL_JSON,
            FEARLESS_01567_SKILL_JSON,
            SURVIVAL_INSTINCT_01581_SKILL_JSON,
            GUTS_01589_SKILL_JSON,
            PERCEPTION_01590_SKILL_JSON,
            OVERPOWER_01591_SKILL_JSON,
            MANUAL_DEXTERITY_01592_SKILL_JSON,
            ROLAND_BANKS_01501_REACTION_JSON,
            ROLAND_BANKS_01501_ELDER_SIGN_JSON,
            DAISY_WALKER_01502_CONSTANT_JSON,
            DAISY_WALKER_01502_ELDER_SIGN_JSON,
            SKIDS_OTOOLE_01503_FREE_JSON,
            SKIDS_OTOOLE_01503_ELDER_SIGN_JSON,
            AGNES_BAKER_01504_REACTION_JSON,
            AGNES_BAKER_01504_ELDER_SIGN_JSON,
            WENDY_ADAMS_01505_REACTION_JSON,
            WENDY_ADAMS_01505_ELDER_SIGN_JSON,
            OLD_BOOK_OF_LORE_01531_ACTION_JSON,
            OLD_BOOK_OF_LORE_01686_ACTION_JSON,
            RESEARCH_LIBRARIAN_01532_REACTION_JSON,
            SCRYING_01561_ACTION_JSON,
            SCRYING_01690_FREE_JSON,
            ARCANE_INITIATE_01563_FORCED_JSON,
            ARCANE_INITIATE_01563_FREE_JSON,
            BOOK_OF_SHADOWS_01570_ACTION_JSON,
            SOUTHSIDE_01127_ACTION_JSON,
            MISKATONIC_UNIVERSITY_01129_ACTION_JSON,
        ] {
            let spec = load_ability_json(json).unwrap();
            let again = serde_json::to_string(&spec).unwrap();
            assert_eq!(load_ability_json(&again).unwrap(), spec);
        }
    }


    #[test]
    fn rcore_r11_remaining_player_cards_load() {
        for json in [
            ROLANDS_38_SPECIAL_01506_ACTION_JSON,
            COVER_UP_01507_REVELATION_JSON,
            COVER_UP_01507_REACTION_JSON,
            COVER_UP_01507_FORCED_JSON,
            NECRONOMICON_01509_REVELATION_JSON,
            NECRONOMICON_01509_CONSTANT_JSON,
            NECRONOMICON_01509_CONSTANT_1_JSON,
            NECRONOMICON_01509_ACTION_JSON,
            ON_THE_LAM_01510_PLAY_JSON,
            HOSPITAL_DEBTS_01511_REVELATION_JSON,
            HOSPITAL_DEBTS_01511_FREE_JSON,
            HOSPITAL_DEBTS_01511_FORCED_JSON,
            HEIRLOOM_OF_HYPERBOREA_01512_REACTION_JSON,
            WENDYS_AMULET_01514_CONSTANT_JSON,
            WENDYS_AMULET_01514_FORCED_JSON,
            ABANDONED_AND_ALONE_01515_REVELATION_JSON,
            MACHETE_01520_ACTION_JSON,
            SHOTGUN_01529_ACTION_JSON,
            MIND_OVER_MATTER_01536_PLAY_JSON,
            BARRICADE_01538_PLAY_JSON,
            BARRICADE_01538_CONSTANT_JSON,
            BARRICADE_01538_FORCED_JSON,
            DISC_OF_ITZAMNA_01541_REACTION_JSON,
            ENCYCLOPEDIA_01542_ACTION_JSON,
            LEO_DE_LUCA_01548_CONSTANT_JSON,
            LEO_DE_LUCA_01554_CONSTANT_JSON,
            ELUSIVE_01550_PLAY_JSON,
            CAT_BURGLAR_01555_CONSTANT_JSON,
            CAT_BURGLAR_01555_ACTION_JSON,
            SURE_GAMBLE_01556_PLAY_JSON,
            SHRIVELLING_01560_ACTION_JSON,
            BLINDING_LIGHT_01566_PLAY_JSON,
            BLINDING_LIGHT_01569_PLAY_JSON,
            MIND_WIPE_01568_PLAY_JSON,
            GROTESQUE_STATUE_01571_REACTION_JSON,
            BASEBALL_BAT_01574_ACTION_JSON,
            WILL_TO_SURVIVE_01585_PLAY_JSON,
            AMNESIA_01596_REVELATION_JSON,
            HAUNTED_01598_REVELATION_JSON,
            HAUNTED_01598_CONSTANT_JSON,
            HAUNTED_01598_ACTION_JSON,
            PSYCHOSIS_01599_REVELATION_JSON,
            PSYCHOSIS_01599_FORCED_JSON,
            PSYCHOSIS_01599_ACTION_JSON,
            HYPOCHONDRIA_01600_REVELATION_JSON,
            HYPOCHONDRIA_01600_FORCED_JSON,
            HYPOCHONDRIA_01600_ACTION_JSON,
            STUBBORN_DETECTIVE_01603_CONSTANT_JSON,
        ] {
            let spec = load_ability_json(json).unwrap();
            let again = serde_json::to_string(&spec).unwrap();
            assert_eq!(load_ability_json(&again).unwrap(), spec);
        }
    }


    #[test]
    fn rcore_r12_remaining_encounter_cards_load() {
        let ritual = load_ability_json(RITUAL_SITE_01156_FORCED_JSON).expect("01156");
        assert_eq!(ritual.hook.flow_id, "seq.framework.round_boundary");
        assert_eq!(ritual.hook.slot, HookSlot::Simultaneous);
        match ritual.condition.normalize() {
            Cond::Tagged(CondTagged::All(parts)) => {
                assert_eq!(parts.len(), 2);
                assert_eq!(
                    parts[0],
                    Cond::eq(Val::step(StepField::Boundary), Val::lit_str("ends"))
                );
                assert_eq!(
                    parts[1],
                    Cond::Tagged(CondTagged::Cmp {
                        left: Val::Char {
                            of: Box::new(Val::entity(EntityRef::Source)),
                            name: CharName::Clues,
                        },
                        op: CmpOp::Lt,
                        right: Val::Mul(
                            Box::new(Val::Count {
                                set: SetSpec::InvestigatorsInGame,
                            }),
                            Box::new(Val::lit_int(2)),
                        ),
                    })
                );
            }
            other => panic!("01156 expected All(phase, boundary, clues lt), got {other:?}"),
        }

        for json in [
            LITA_CHANTLER_01117_CONSTANT_JSON,
            LITA_CHANTLER_01117_REACTION_JSON,
            LITA_CHANTLER_01117_PARLEY_JSON,
            EASTTOWN_01132_CONSTANT_JSON,
            ARKHAM_WOODS_01152_CONSTANT_JSON,
            ARKHAM_WOODS_01153_CONSTANT_JSON,
            ARKHAM_WOODS_01154_CONSTANT_JSON,
            RITUAL_SITE_01156_FORCED_JSON,
            UMORDHOTHS_WRATH_01158_REVELATION_JSON,
            FROZEN_IN_FEAR_01164_REVELATION_JSON,
            FROZEN_IN_FEAR_01164_CONSTANT_JSON,
            FROZEN_IN_FEAR_01164_FORCED_JSON,
            DISSONANT_VOICES_01165_REVELATION_JSON,
            DISSONANT_VOICES_01165_CONSTANT_JSON,
            DISSONANT_VOICES_01165_FORCED_JSON,
            CRYPT_CHILL_01167_REVELATION_JSON,
            OBSCURING_FOG_01168_REVELATION_JSON,
            OBSCURING_FOG_01168_CONSTANT_JSON,
            OBSCURING_FOG_01168_FORCED_JSON,
            MYSTERIOUS_CHANTING_01171_REVELATION_JSON,
            ON_WINGS_OF_DARKNESS_01173_REVELATION_JSON,
            LOCKED_DOOR_01174_REVELATION_JSON,
            LOCKED_DOOR_01174_CONSTANT_JSON,
            LOCKED_DOOR_01174_ACTION_JSON,
            THE_YELLOW_SIGN_01176_REVELATION_JSON,
            OFFER_OF_POWER_01178_REVELATION_JSON,
            DREAMS_OF_RLYEH_01182_REVELATION_JSON,
            DREAMS_OF_RLYEH_01182_CONSTANT_JSON,
            DREAMS_OF_RLYEH_01182_ACTION_JSON,
            THE_MASKED_HUNTER_01121B_CONSTANT_JSON,
            HERMAN_COLLINS_01138_ACTION_JSON,
            UMORDHOTH_01157_FORCED_JSON,
            UMORDHOTH_01157_ACTION_JSON,
            WIZARD_OF_THE_ORDER_01170_FORCED_JSON,
            HUNTING_NIGHTGAUNT_01172_CONSTANT_JSON,
            SCREECHING_BYAKHEE_01175_CONSTANT_JSON,
            YITHIAN_OBSERVER_01177_FORCED_JSON,
            RELENTLESS_DARK_YOUNG_01179_FORCED_JSON,
            WHATS_GOING_ON_01105_AGENDA_JSON,
            RISE_OF_THE_GHOULS_01106_AGENDA_JSON,
            THEYRE_GETTING_OUT_01107_FORCED_0_JSON,
            THEYRE_GETTING_OUT_01107_FORCED_1_JSON,
            THEYRE_GETTING_OUT_01107_ADVANCE_JSON,
            ARKHAM_WOODS_01143_AGENDA_JSON,
            THE_RITUAL_BEGINS_01144_CONSTANT_JSON,
            THE_RITUAL_BEGINS_01144_ADVANCE_JSON,
            VENGEANCE_AWAITS_01145_AGENDA_JSON,
            TRAPPED_01108_ACT_JSON,
            THE_BARRIER_01109_ACT_JSON,
            WHAT_HAVE_YOU_DONE_01110_ACT_JSON,
            UNCOVERING_THE_CONSPIRACY_01123_ACTION_JSON,
            UNCOVERING_THE_CONSPIRACY_01123_ADVANCE_JSON,
            INVESTIGATING_THE_TRAIL_01146_ACT_JSON,
            INTO_THE_DARKNESS_01147_ACT_JSON,
            DISRUPTING_THE_RITUAL_01148_ACTION_JSON,
            DISRUPTING_THE_RITUAL_01148_ADVANCE_JSON,
        ] {
            let spec = load_ability_json(json).unwrap();
            let again = serde_json::to_string(&spec).unwrap();
            assert_eq!(load_ability_json(&again).unwrap(), spec);
        }
    }



    #[test]
    fn rcore_keywords_uses_fast_commit_load() {
        for json in [
            ROLANDS_38_SPECIAL_01506_USES_KEYWORD_JSON,
            AUTOMATIC_45_01516_USES_KEYWORD_JSON,
            FIRST_AID_01519_USES_KEYWORD_JSON,
            FIRST_AID_01519_DISCARD_EMPTY_CONSTANT_JSON,
            SHOTGUN_01529_USES_KEYWORD_JSON,
            DERRINGER_41_01547_USES_KEYWORD_JSON,
            FORBIDDEN_KNOWLEDGE_01558_USES_KEYWORD_JSON,
            FORBIDDEN_KNOWLEDGE_01558_DISCARD_EMPTY_CONSTANT_JSON,
            SHRIVELLING_01560_USES_KEYWORD_JSON,
            SCRYING_01561_USES_KEYWORD_JSON,
            GROTESQUE_STATUE_01571_USES_KEYWORD_JSON,
            GROTESQUE_STATUE_01571_DISCARD_EMPTY_CONSTANT_JSON,
            FLASHLIGHT_01587_USES_KEYWORD_JSON,
            FIRST_AID_01683_USES_KEYWORD_JSON,
            FIRST_AID_01683_DISCARD_EMPTY_CONSTANT_JSON,
            OLD_BOOK_OF_LORE_01686_USES_KEYWORD_JSON,
            LOCKPICKS_01687_USES_KEYWORD_JSON,
            LOCKPICKS_01687_DISCARD_EMPTY_CONSTANT_JSON,
            DERRINGER_41_01688_USES_KEYWORD_JSON,
            RITE_OF_SEEKING_01689_USES_KEYWORD_JSON,
            SCRYING_01690_USES_KEYWORD_JSON,
            MAGNIFYING_GLASS_01530_FAST_PLAY_JSON,
            MAGNIFYING_GLASS_01540_FAST_PLAY_JSON,
            SWITCHBLADE_01544_FAST_PLAY_JSON,
            GUTS_01589_MAX_COMMIT_CONSTANT_JSON,
            PERCEPTION_01590_MAX_COMMIT_CONSTANT_JSON,
            OVERPOWER_01591_MAX_COMMIT_CONSTANT_JSON,
            MANUAL_DEXTERITY_01592_MAX_COMMIT_CONSTANT_JSON,
            UNEXPECTED_COURAGE_01593_MAX_COMMIT_CONSTANT_JSON,
            OPPORTUNIST_01553_COMMIT_ONLY_CONSTANT_JSON,
        ] {
            let spec = load_ability_json(json).unwrap();
            let again = serde_json::to_string(&spec).unwrap();
            assert_eq!(load_ability_json(&again).unwrap(), spec);
        }
    }

    #[test]
    fn rcore_r1_simplest_player_plays_load() {
        let hot = load_ability_json(HOT_STREAK_01557_PLAY_JSON).expect("01557");
        assert_eq!(hot.ability_kind, AbilityKind::Play);
        assert!(hot.costs.steps().is_empty());
        match &hot.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.effect.gain_resource");
                assert_eq!(env.get("amount"), Some(&EnvValue::Int(10)));
            }
            other => panic!("expected nest, got {other:?}"),
        }

        let cache2 = load_ability_json(EMERGENCY_CACHE_01693_PLAY_JSON).expect("01693");
        match &cache2.effects.steps[0] {
            EffIr::And { left, right } => {
                assert_eq!(left.group.len(), 1);
                assert_eq!(right.group.len(), 1);
                match &left.group[0] {
                    EffIr::Flow { flow_id, .. } => {
                        assert_eq!(flow_id, "seq.effect.gain_resource")
                    }
                    other => panic!("expected gain flow in left group, got {other:?}"),
                }
                match &right.group[0] {
                    EffIr::Flow { flow_id, .. } => {
                        assert_eq!(flow_id, "seq.draw.investigator")
                    }
                    other => panic!("expected draw flow in right group, got {other:?}"),
                }
            }
            other => panic!("expected and {{ left, right }} SeqGroups, got {other:?}"),
        }
        // Ability effects is always an array; And sides are bare flow — not {group:[flow]}.
        let cache2_wire: serde_json::Value =
            serde_json::from_str(&serde_json::to_string(&cache2).unwrap()).unwrap();
        assert!(cache2_wire["effects"].is_array());
        let and = &cache2_wire["effects"][0]["and"];
        assert!(and["left"].get("flow").is_some(), "left should be bare flow");
        assert!(and["left"].get("group").is_none());
        assert!(and["right"].get("flow").is_some(), "right should be bare flow");
        assert!(and["right"].get("group").is_none());

        let flame = load_ability_json(DRAWN_TO_THE_FLAME_01564_PLAY_JSON).expect("01564");
        match &flame.effects.steps[0] {
            EffIr::Then { before, then } => {
                assert_eq!(before.group.len(), 1);
                assert_eq!(then.group.len(), 1);
                match &before.group[0] {
                    EffIr::Flow { flow_id, .. } => assert_eq!(flow_id, "seq.draw.encounter"),
                    other => panic!("expected draw flow in before group, got {other:?}"),
                }
                match &then.group[0] {
                    EffIr::Flow { flow_id, env, .. } => {
                        assert_eq!(flow_id, "seq.effect.discover_clue");
                        assert_eq!(env.get("amount"), Some(&EnvValue::Int(2)));
                    }
                    other => panic!("expected discover flow in then group, got {other:?}"),
                }
            }
            other => panic!("expected then {{ before, then }} SeqGroups, got {other:?}"),
        }
        let flame_wire: serde_json::Value =
            serde_json::from_str(&serde_json::to_string(&flame).unwrap()).unwrap();
        assert!(flame_wire["effects"].is_array());
        let then = &flame_wire["effects"][0]["then"];
        assert!(then["before"].get("flow").is_some());
        assert!(then["before"].get("group").is_none());
        assert!(then["then"].get("flow").is_some());
        assert!(then["then"].get("group").is_none());

        let hunch = load_ability_json(WORKING_A_HUNCH_01537_PLAY_JSON).expect("01537");
        assert!(hunch.costs.steps().is_empty());
        match &hunch.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.effect.discover_clue");
                assert_eq!(env.get("amount"), Some(&EnvValue::Int(1)));
            }
            other => panic!("expected nest, got {other:?}"),
        }

        let evidence = load_ability_json(EVIDENCE_01522_PLAY_JSON).expect("01522");
        assert_eq!(evidence.hook.flow_id, "seq.enemy.defeat");
        assert_eq!(evidence.hook.slot, HookSlot::After);
        assert_eq!(
            evidence.condition.normalize(),
            Cond::eq(
                Val::controller_of(Val::step(StepField::CauseSource)),
                Val::entity(EntityRef::Controller)
            )
        );

        let sneak = load_ability_json(SNEAK_ATTACK_01552_PLAY_JSON).expect("01552");
        match &sneak.effects.steps[0] {
            EffIr::Ask {
                kind,
                candidates,
                cont,
                ..
            } => {
                assert_eq!(kind, "target_entity");
                match candidates {
                    CandidatesIr::Filter(f) => {
                        assert_eq!(f.entity, FilterEntity::Enemy);
                        assert_eq!(f.exhausted, Some(true));
                        assert_eq!(
                            f.at.as_ref(),
                            Some(&Val::location_of(Val::entity(EntityRef::Controller)))
                        );
                    }
                    other => panic!("expected filter, got {other:?}"),
                }
                match cont.as_ref() {
                    EffIr::Flow { flow_id, env, .. } => {
                        assert_eq!(flow_id, "seq.effect.deal");
                        assert_eq!(env.get("amount"), Some(&EnvValue::Int(2)));
                        assert_eq!(
                            env.get("target"),
                            Some(&EnvValue::Str("memory:picked_enemy".into()))
                        );
                    }
                    other => panic!("expected damage nest, got {other:?}"),
                }
            }
            other => panic!("expected ask, got {other:?}"),
        }

        for json in [
            HOT_STREAK_01557_PLAY_JSON,
            EMERGENCY_CACHE_01693_PLAY_JSON,
            DRAWN_TO_THE_FLAME_01564_PLAY_JSON,
            WORKING_A_HUNCH_01537_PLAY_JSON,
            EVIDENCE_01522_PLAY_JSON,
            SNEAK_ATTACK_01552_PLAY_JSON,
            EMERGENCY_CACHE_01588_PLAY_JSON,
        ] {
            let spec = load_ability_json(json).unwrap();
            let again = serde_json::to_string(&spec).unwrap();
            assert_eq!(load_ability_json(&again).unwrap(), spec);
        }
    }

    #[test]
    fn downpour_12158_revelation_and_st7_load() {
        let spec = load_ability_json(DOWNPOUR_12158_REVELATION_JSON).expect("12158");
        match &spec.effects.steps[0] {
            EffIr::Flow { env, .. } => {
                assert_eq!(env.get("skill"), Some(&EnvValue::Str("agility".into())));
            }
            other => panic!("expected nest, got {other:?}"),
        }
        let eff = load_eff_json(DOWNPOUR_12158_ST7_FAIL_BY_EACH_JSON).expect("st7");
        match &eff.steps[0] {
            EffIr::Ask { kind, cont, .. } => {
                assert_eq!(kind, "choose_branch");
                match cont.as_ref() {
                    EffIr::If {
                        then, else_branch, ..
                    } => {
                        match then.as_ref() {
                            EffIr::Flow { flow_id, .. } => {
                                assert_eq!(flow_id, "seq.effect.lose_action")
                            }
                            other => panic!("expected lose_action, got {other:?}"),
                        }
                        match else_branch.as_ref() {
                            EffIr::Flow { flow_id, .. } => {
                                assert_eq!(flow_id, "seq.effect.place_clue")
                            }
                            other => panic!("expected place_clue, got {other:?}"),
                        }
                    }
                    other => panic!("expected if, got {other:?}"),
                }
            }
            other => panic!("expected ask, got {other:?}"),
        }
    }

    #[test]
    fn crossfire_12165_revelation_and_st7_on_fail_load() {
        let spec = load_ability_json(CROSSFIRE_12165_REVELATION_JSON).expect("12165");
        match &spec.effects.steps[0] {
            EffIr::Flow { env, inserts, .. } => {
                assert!(!env.contains_key("st7_plan"));
                assert!(skill_test_insert_body(inserts, SkillTestInsertAt::InSt7Batch).is_some());
            }
            other => panic!("expected skill_test flow, got {other:?}"),
        }
        let eff = load_eff_json(CROSSFIRE_12165_ST7_ON_FAIL_JSON).expect("on_fail");
        match &eff.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.effect.deal");
                assert_eq!(
                    env.get("target"),
                    Some(&EnvValue::Val(Val::each_in(SetSpec::matching_at(FilterEntity::Investigator, Some(Val::location_of(Val::entity(EntityRef::Controller)))))))
                );
            }
            other => panic!("expected nest, got {other:?}"),
        }
    }

    #[test]
    fn m1911_12019_action_spend_ammo_fight_loads() {
        let spec = load_ability_json(M1911_12019_ACTION_JSON).expect("12019");
        assert_eq!(spec.ability_kind, AbilityKind::Action);
        assert_eq!(
            spec.costs,
            PayBody::one(pay_spend_token("ammo", 1))
        );
        match &spec.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.action.fight");
                assert_eq!(env.get("skill_modifier"), Some(&EnvValue::Int(1)));
                assert_eq!(env.get("damage_bonus"), Some(&EnvValue::Int(1)));
            }
            other => panic!("expected nest, got {other:?}"),
        }
        let again = serde_json::to_string(&spec).unwrap();
        assert_eq!(load_ability_json(&again).unwrap(), spec);
    }

    #[test]
    fn raising_suspicions_12160_place_doom_or_surge_loads() {
        let spec = load_ability_json(RAISING_SUSPICIONS_12160_REVELATION_JSON).expect("12160");
        assert_eq!(spec.ability_kind, AbilityKind::Revelation);
        match &spec.effects.steps[0] {
            EffIr::Seq(xs) => {
                assert_eq!(xs.len(), 2);
                match &xs[0] {
                    EffIr::Flow { flow_id, env, .. } => {
                        assert_eq!(flow_id, "seq.effect.place_doom");
                        assert_eq!(
                            env.get("target"),
                            Some(&EnvValue::Str("nearest_enemy_without_doom".into()))
                        );
                    }
                    other => panic!("expected place_doom nest, got {other:?}"),
                }
                match &xs[1] {
                    EffIr::If { pred, then, else_branch } => {
                        assert_eq!(
                            pred.normalize(),
                            Cond::Tagged(CondTagged::CreatedEq {
                                step: CreatedStep::Prev,
                                n: 0,
                            })
                        );
                        match then.as_ref() {
                            EffIr::Flow { flow_id, .. } => {
                                assert_eq!(flow_id, "seq.effect.register")
                            }
                            other => panic!("expected surge nest, got {other:?}"),
                        }
                        assert!(matches!(else_branch.as_ref(), EffIr::Pass));
                    }
                    other => panic!("expected if, got {other:?}"),
                }
            }
            other => panic!("expected seq, got {other:?}"),
        }
        let again = serde_json::to_string(&spec).unwrap();
        assert_eq!(load_ability_json(&again).unwrap(), spec);
    }

    #[test]
    fn orne_library_12120_and_dormitories_12117_load() {
        let orne = load_ability_json(ORNE_LIBRARY_12120_ACTION_JSON).expect("12120");
        assert!(orne.costs.steps().is_empty());
        assert_eq!(
            orne.limit,
            LimitIr::OncePer {
                once_per: LimitPeriod::Game
            }
        );
        match &orne.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.draw.investigator");
                assert_eq!(env.get("amount"), Some(&EnvValue::Int(3)));
            }
            other => panic!("expected draw flow, got {other:?}"),
        }

        let dorm = load_ability_json(DORMITORIES_12117_ACTION_JSON).expect("12117");
        match &dorm.effects.steps[0] {
            EffIr::Seq(xs) => {
                assert_eq!(xs.len(), 2);
                for x in xs {
                    match x {
                        EffIr::Flow { flow_id, .. } => assert_eq!(flow_id, "seq.effect.heal"),
                        other => panic!("expected heal nest, got {other:?}"),
                    }
                }
            }
            other => panic!("expected heal seq, got {other:?}"),
        }
    }

    #[test]
    fn warren_and_science_hall_discover_hooks_load() {
        let warren = load_ability_json(WARREN_OBSERVATORY_12119_REACTION_JSON).expect("12119");
        assert_eq!(warren.ability_kind, AbilityKind::Reaction);
        assert_eq!(warren.hook.flow_id, "seq.effect.discover_clue");
        assert_eq!(warren.hook.slot, HookSlot::After);
        assert_eq!(
            warren.condition.normalize(),
            Cond::eq(
                Val::step(StepField::Location),
                Val::location_of(Val::entity(EntityRef::Source)),
            )
        );

        let hall = load_ability_json(SCIENCE_HALL_12118_FORCED_JSON).expect("12118");
        assert_eq!(hall.ability_kind, AbilityKind::Forced);
        match &hall.effects.steps[0] {
            EffIr::Ask { kind, cont, .. } => {
                assert_eq!(kind, "discard_select");
                match cont.as_ref() {
                    EffIr::Flow { flow_id, env, .. } => {
                        assert_eq!(flow_id, "seq.effect.discard_card");
                        assert_eq!(
                            env.get("card"),
                            Some(&EnvValue::Str("memory:discarded_card".into()))
                        );
                    }
                    other => panic!("expected discard nest, got {other:?}"),
                }
            }
            other => panic!("expected ask, got {other:?}"),
        }
    }

    #[test]
    fn miskatonic_quad_12116_and_friends_room_12113_load() {
        let quad = load_ability_json(MISKATONIC_QUAD_12116_FREE_JSON).expect("12116");
        assert_eq!(quad.ability_kind, AbilityKind::Free);
        match quad.condition.normalize() {
            Cond::Tagged(CondTagged::All(parts)) => {
                assert_eq!(parts.len(), 2);
                assert_eq!(
                    parts[0],
                    Cond::eq(
                        Val::entity(EntityRef::Triggerer),
                        Val::entity(EntityRef::ActiveInvestigator)
                    )
                );
                match &parts[1] {
                    Cond::Tagged(CondTagged::Any(xs)) => {
                        assert_eq!(xs.len(), 2);
                        for (i, n) in [1, 2].into_iter().enumerate() {
                            assert_eq!(
                                xs[i],
                                Cond::Tagged(CondTagged::Cmp {
                                    left: Val::Count {
                                        set: SetSpec::InvestigatorsInGame,
                                    },
                                    op: CmpOp::Eq,
                                    right: Val::lit_int(n),
                                })
                            );
                        }
                    }
                    other => panic!("expected Any count, got {other:?}"),
                }
            }
            other => panic!("expected All(turn, Any count), got {other:?}"),
        };
        match &quad.effects.steps[0] {
            EffIr::Ask { kind, cont, .. } => {
                assert_eq!(kind, "target_entity");
                match cont.as_ref() {
                    EffIr::Flow { flow_id, env, .. } => {
                        assert_eq!(flow_id, "seq.effect.move");
                        assert_eq!(
                            env.get("destination"),
                            Some(&EnvValue::Str("memory:picked_location".into()))
                        );
                    }
                    other => panic!("expected move nest, got {other:?}"),
                }
            }
            other => panic!("expected ask, got {other:?}"),
        }

        let room = load_ability_json(YOUR_FRIENDS_ROOM_12113_ACTION_JSON).expect("12113");
        assert_eq!(room.ability_kind, AbilityKind::Action);
        match &room.effects.steps[0] {
            EffIr::Seq(xs) => {
                assert_eq!(xs.len(), 2);
                match &xs[1] {
                    EffIr::Ask { kind, cont, .. } => {
                        assert_eq!(kind, "target_entity");
                        match cont.as_ref() {
                            EffIr::Seq(inner) => {
                                assert_eq!(inner.len(), 3);
                                match &inner[2] {
                                    EffIr::Flow { flow_id, env, .. } => {
                                        assert_eq!(flow_id, "seq.engage");
                                        assert_eq!(
                                            env.get("mode"),
                                            Some(&EnvValue::Str("effect".into()))
                                        );
                                    }
                                    other => panic!("expected engage nest, got {other:?}"),
                                }
                            }
                            other => panic!("expected engage seq, got {other:?}"),
                        }
                    }
                    other => panic!("expected ask, got {other:?}"),
                }
            }
            other => panic!("expected seq, got {other:?}"),
        }
        let again = serde_json::to_string(&room).unwrap();
        assert_eq!(load_ability_json(&again).unwrap(), room);
    }

    #[test]
    fn b9_volume_merchant_covert_bodyguards_load() {
        let m = load_ability_json(MERCHANT_DISTRICT_12151_FREE_JSON).expect("12151");
        assert_eq!(m.ability_kind, AbilityKind::Free);
        match m.condition.normalize() {
            Cond::Tagged(CondTagged::All(parts)) => {
                assert_eq!(
                    parts[0],
                    Cond::eq(
                        Val::entity(EntityRef::Triggerer),
                        Val::entity(EntityRef::ActiveInvestigator)
                    )
                );
                match &parts[1] {
                    Cond::Tagged(CondTagged::Any(xs)) => {
                        assert_eq!(xs.len(), 2);
                        for (i, n) in [1, 2].into_iter().enumerate() {
                            assert_eq!(
                                xs[i],
                                Cond::Tagged(CondTagged::Cmp {
                                    left: Val::Count {
                                        set: SetSpec::InvestigatorsInGame,
                                    },
                                    op: CmpOp::Eq,
                                    right: Val::lit_int(n),
                                })
                            );
                        }
                    }
                    other => panic!("expected Any count, got {other:?}"),
                }
            }
            other => panic!("expected All(turn, Any count), got {other:?}"),
        };

        let covert = load_ability_json(COVERT_OPS_12008_REACTION_JSON).expect("12008");
        assert_eq!(covert.hook.flow_id, "seq.effect.evade");
        assert_eq!(covert.costs, PayBody::one(pay_exhaust_source()));
        match &covert.effects.steps[0] {
            EffIr::Ask { kind, .. } => assert_eq!(kind, "choose_branch"),
            other => panic!("expected ask, got {other:?}"),
        }

        let b16 = load_ability_json(BODYGUARD_12016_REACTION_JSON).expect("12016");
        let b27 = load_ability_json(BODYGUARD_12027_REACTION_JSON).expect("12027");
        assert_eq!(b16.hook.flow_id, "seq.effect.defeat");
        match (&b16.effects.steps[0], &b27.effects.steps[0]) {
            (EffIr::Ask { cont: c1, .. }, EffIr::Ask { cont: c2, .. }) => {
                match (c1.as_ref(), c2.as_ref()) {
                    (EffIr::Flow { env: e1, .. }, EffIr::Flow { env: e2, .. }) => {
                        assert_eq!(e1.get("amount"), Some(&EnvValue::Int(1)));
                        assert_eq!(e2.get("amount"), Some(&EnvValue::Int(2)));
                    }
                    other => panic!("expected damage flows, got {other:?}"),
                }
            }
            other => panic!("expected asks, got {other:?}"),
        }
    }

    #[test]
    fn b9_decay_chamber_herald_mark_detective_locations_load() {
        let decay = load_ability_json(UNNATURAL_DECAY_12191_REVELATION_JSON).expect("12191");
        let st7 = load_eff_json(UNNATURAL_DECAY_12191_ST7_ON_FAIL_JSON).expect("st7");
        assert!(matches!(&st7.steps[0], EffIr::Ask { .. }));
        match &decay.effects.steps[0] {
            EffIr::Flow { env, .. } => assert_eq!(env.get("difficulty"), Some(&EnvValue::Int(4))),
            other => panic!("expected skill_test, got {other:?}"),
        }

        let chamber = load_ability_json(BLACK_CHAMBER_12009_FORCED_JSON).expect("12009");
        assert_eq!(chamber.hook.flow_id, "seq.effect.evade");
        match &chamber.effects.steps[0] {
            EffIr::Seq(xs) => match &xs[1] {
                EffIr::If { then, .. } => match then.as_ref() {
                    EffIr::Seq(inner) => {
                        assert_eq!(inner.len(), 3);
                        match &inner[0] {
                            EffIr::Flow { flow_id, .. } => {
                                assert_eq!(flow_id, "seq.effect.ready")
                            }
                            other => panic!("expected ready, got {other:?}"),
                        }
                    }
                    other => panic!("expected seq, got {other:?}"),
                },
                other => panic!("expected if, got {other:?}"),
            },
            other => panic!("expected seq, got {other:?}"),
        }

        let herald = load_ability_json(HERALD_OF_FLAME_12178_FORCED_JSON).expect("12178");
        match &herald.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.effect.heal");
                assert_eq!(
                    env.get("target"),
                    Some(&EnvValue::Val(Val::each_in(SetSpec::matching_at(FilterEntity::Enemy, Some(Val::location_of(Val::entity(EntityRef::Source)))))))
                );
            }
            other => panic!("expected heal nest, got {other:?}"),
        }

        let mark_r = load_ability_json(MARK_OF_ELOKOSS_12137_REVELATION_JSON).expect("rev");
        let mark_a = load_ability_json(MARK_OF_ELOKOSS_12137_ACTION_JSON).expect("act");
        assert!(mark_a.costs.steps().is_empty());
        match &mark_r.effects.steps[0] {
            EffIr::Flow { flow_id, .. } => assert_eq!(flow_id, "seq.zone.move"),
            other => panic!("expected nest, got {other:?}"),
        }

        let det = load_ability_json(DETECTIVES_INTUITION_12005_PLAY_JSON).expect("12005");
        assert_eq!(det.ability_kind, AbilityKind::Play);
        match &det.effects.steps[0] {
            EffIr::Seq(xs) => assert_eq!(xs.len(), 2),
            other => panic!("expected seq, got {other:?}"),
        }

        let uptown = load_ability_json(UPTOWN_12147_ACTION_JSON).expect("12147");
        assert_eq!(
            uptown.limit,
            LimitIr::OncePer {
                once_per: LimitPeriod::Game
            }
        );
        match &uptown.effects.steps[0] {
            EffIr::Ask { kind, .. } => assert_eq!(kind, "assign_amount"),
            other => panic!("expected ask, got {other:?}"),
        }

        let north = load_ability_json(NORTHSIDE_12149_ACTION_JSON).expect("12149");
        let mut spend_env = BTreeMap::new();
        spend_env.insert("amount".into(), EnvValue::Int(5));
        spend_env.insert("investigator".into(), EnvValue::Str("triggerer".into()));
        assert_eq!(
            north.costs,
            PayBody::one(pay_flow("seq.effect.spend_resources", spend_env))
        );
    }

    #[test]
    fn hellhound_12122_phase_attack_discard_loads() {
        let spec = load_ability_json(HELLHOUND_12122_FORCED_JSON).expect("12122");
        assert_eq!(spec.hook.flow_id, "seq.enemy.attack");
        match spec.condition.normalize() {
            Cond::Tagged(CondTagged::All(xs)) => {
                assert_eq!(xs.len(), 3);
                assert_eq!(
                    xs[0],
                    Cond::eq(Val::step(StepField::Subject), Val::entity(EntityRef::Source))
                );
                assert_eq!(
                    xs[1],
                    Cond::eq(
                        Val::step(StepField::Target),
                        Val::entity(EntityRef::Controller),
                    )
                );
                assert_eq!(
                    xs[2],
                    Cond::eq(Val::step(StepField::AttackKind), Val::lit_str("phase"))
                );
            }
            other => panic!("expected All, got {other:?}"),
        }
        match &spec.effects.steps[0] {
            EffIr::Ask { kind, .. } => assert_eq!(kind, "discard_select"),
            other => panic!("expected ask, got {other:?}"),
        }
    }

    #[test]
    fn unspeakable_truths_12125_three_units_load() {
        let rev = load_ability_json(UNSPEAKABLE_TRUTHS_12125_REVELATION_JSON).expect("rev");
        assert_eq!(rev.ability_kind, AbilityKind::Revelation);
        match &rev.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.zone.move");
                assert_eq!(
                    env.get("to"),
                    Some(&EnvValue::Val(Val::threat_area_of(Val::entity(EntityRef::Controller))))
                );
            }
            other => panic!("expected nest, got {other:?}"),
        }
        let forced = load_ability_json(UNSPEAKABLE_TRUTHS_12125_FORCED_JSON).expect("forced");
        assert_eq!(forced.hook.flow_id, "seq.effect.discover_clue");
        let act = load_ability_json(UNSPEAKABLE_TRUTHS_12125_ACTION_JSON).expect("action");
        assert!(act.costs.steps().is_empty(), "activate [action]x2 is channel");
    }

    #[test]
    fn noxious_smoke_12130_and_putrid_vapors_12192_load() {
        let smoke = load_ability_json(NOXIOUS_SMOKE_12130_REVELATION_JSON).expect("12130");
        match &smoke.effects.steps[0] {
            EffIr::Ask { kind, cont, .. } => {
                assert_eq!(kind, "choose_branch");
                match cont.as_ref() {
                    EffIr::Flow { env, .. } => {
                assert_eq!(
                            env.get("skill"),
                            Some(&EnvValue::Str("memory:picked_skill".into()))
                        );
                    }
                    other => panic!("expected nest, got {other:?}"),
                }
            }
            other => panic!("expected ask, got {other:?}"),
        }
        let st7 = load_eff_json(NOXIOUS_SMOKE_12130_ST7_FAIL_BY_EACH_JSON).expect("st7");
        assert!(matches!(&st7.steps[0], EffIr::Flow { .. }));

        let putrid = load_ability_json(PUTRID_VAPORS_12192_REVELATION_JSON).expect("12192");
        match &putrid.effects.steps[0] {
            EffIr::Flow { env, inserts, .. } => {
                assert_eq!(env.get("skill"), Some(&EnvValue::Str("agility".into())));
                assert!(!env.contains_key("st7_plan"));
                assert!(skill_test_insert_body(inserts, SkillTestInsertAt::InSt7Batch).is_some());
            }
            other => panic!("expected nest, got {other:?}"),
        }
        let on_fail = load_eff_json(PUTRID_VAPORS_12192_ST7_ON_FAIL_JSON).expect("on_fail");
        match &on_fail.steps[0] {
            EffIr::Seq(xs) => {
                assert_eq!(xs.len(), 2);
                assert!(matches!(xs[0], EffIr::Flow { .. }));
                assert!(matches!(xs[1], EffIr::Ask { .. }));
            }
            other => panic!("expected seq, got {other:?}"),
        }
    }

    #[test]
    fn downtown_12145_and_olivier_12046_load() {
        let downtown = load_ability_json(DOWNTOWN_12145_REACTION_JSON).expect("12145");
        assert_eq!(downtown.hook.flow_id, "seq.effect.discover_clue");
        match &downtown.effects.steps[0] {
            EffIr::Flow { flow_id, .. } => assert_eq!(flow_id, "seq.effect.gain_resource"),
            other => panic!("expected gain flow, got {other:?}"),
        }

        let olivier_c =
            load_ability_json(OLIVIER_BISHOP_12046_CONSTANT_JSON).expect("12046 constant");
        assert_eq!(olivier_c.ability_kind, AbilityKind::Constant);
        match &olivier_c.effects.steps[0] {
            EffIr::Flow { env, .. } => {
                assert_eq!(env.get("stat"), Some(&EnvValue::Str("skill_agility".into())));
                assert_eq!(env.get("lifetime"), Some(&EnvValue::Str("while_in_play".into())));
            }
            other => panic!("expected agility FoldStat, got {other:?}"),
        }

        let olivier = load_ability_json(OLIVIER_BISHOP_12046_FREE_JSON).expect("12046");
        assert_eq!(olivier.ability_kind, AbilityKind::Free);
        assert_eq!(olivier.costs, PayBody::one(pay_exhaust_source()));
        match &olivier.effects.steps[0] {
            EffIr::Ask { kind, .. } => assert_eq!(kind, "target_entity"),
            other => panic!("expected ask, got {other:?}"),
        }
    }

    #[test]
    fn sewer_zealot_mutated_gangster_load() {
        let sewer = load_ability_json(SEWER_TUNNELS_12184_FORCED_JSON).expect("12184");
        assert_eq!(
            sewer.condition.normalize(),
            Cond::eq(
                Val::step(StepField::Destination),
                Val::location_of(Val::entity(EntityRef::Source)),
            )
        );

        let zealot = load_ability_json(ZEALOT_12188_FORCED_JSON).expect("12188");
        match zealot.condition.normalize() {
            Cond::Tagged(CondTagged::All(xs)) => {
                assert_eq!(xs.len(), 3);
                assert_eq!(
                    xs[0],
                    Cond::eq(Val::step(StepField::Subject), Val::entity(EntityRef::Source))
                );
                assert_eq!(
                    xs[1],
                    Cond::eq(Val::zone_of(Val::step(StepField::Origin)), Val::lit_str("out_of_play"))
                );
                assert_eq!(
                    xs[2],
                    Cond::eq(Val::zone_of(Val::step(StepField::Destination)), Val::lit_str("in_play"))
                );
            }
            other => panic!("expected All, got {other:?}"),
        }

        let mutated = load_ability_json(MUTATED_EXPERIMENT_12132_FORCED_JSON).expect("12132");
        assert_eq!(mutated.hook.slot, HookSlot::Simultaneous);
        assert_eq!(mutated.hook.flow_id, "seq.enemy.defeat");

        let gangster = load_ability_json(ROGUE_GANGSTER_12164_FORCED_JSON).expect("12164");
        match &gangster.effects.steps[0] {
            EffIr::Seq(xs) => match &xs[1] {
                EffIr::If { then, .. } => match then.as_ref() {
                    EffIr::Flow { flow_id, .. } => assert_eq!(flow_id, "seq.enemy.attack"),
                    other => panic!("expected attack nest, got {other:?}"),
                },
                other => panic!("expected if, got {other:?}"),
            },
            other => panic!("expected seq, got {other:?}"),
        }
    }

    #[test]
    fn lesson_learned_12022_and_breaking_point_12015_load() {
        let lesson = load_ability_json(LESSON_LEARNED_12022_PLAY_JSON).expect("12022");
        assert_eq!(lesson.ability_kind, AbilityKind::Play);
        assert_eq!(lesson.hook.flow_id, "seq.enemy.attack");
        assert!(lesson.costs.steps().is_empty());
        assert_eq!(
            lesson.condition.normalize(),
            Cond::eq(
                Val::step(StepField::Target),
                Val::entity(EntityRef::Controller),
            )
        );
        match &lesson.effects.steps[0] {
            EffIr::Flow { flow_id, .. } => assert_eq!(flow_id, "seq.effect.discover_clue"),
            other => panic!("expected discover nest, got {other:?}"),
        }

        let bp = load_ability_json(BREAKING_POINT_12015_REVELATION_JSON).expect("12015");
        match &bp.effects.steps[0] {
            EffIr::Seq(xs) => {
                assert_eq!(xs.len(), 3);
                match &xs[1] {
                    EffIr::If { pred, .. } => assert_eq!(
                        pred.normalize(),
                        Cond::Tagged(CondTagged::Cmp {
                            left: Val::Char {
                                of: Box::new(Val::entity(EntityRef::Controller)),
                                name: CharName::RemainingSanity,
                            },
                            op: CmpOp::Le,
                            right: Val::lit_int(6),
                        })
                    ),
                    other => panic!("expected if@6, got {other:?}"),
                }
                match &xs[2] {
                    EffIr::If { pred, .. } => assert_eq!(
                        pred.normalize(),
                        Cond::Tagged(CondTagged::Cmp {
                            left: Val::Char {
                                of: Box::new(Val::entity(EntityRef::Controller)),
                                name: CharName::RemainingSanity,
                            },
                            op: CmpOp::Le,
                            right: Val::lit_int(3),
                        })
                    ),
                    other => panic!("expected if@3, got {other:?}"),
                }
            }
            other => panic!("expected seq, got {other:?}"),
        }
        let again = serde_json::to_string(&bp).unwrap();
        assert_eq!(load_ability_json(&again).unwrap(), bp);
    }

    #[test]
    fn b10_downtown_red_herring_ashen_load() {
        let dt = load_ability_json(DOWNTOWN_12146_REACTION_JSON).expect("12146");
        assert_eq!(dt.hook.flow_id, "seq.effect.discover_clue");
        match &dt.effects.steps[0] {
            EffIr::Ask { kind, cont, .. } => {
                assert_eq!(kind, "target_entity");
                match cont.as_ref() {
                    EffIr::Flow { flow_id, env, .. } => {
                        assert_eq!(flow_id, "seq.effect.heal");
                        assert_eq!(env.get("kind"), Some(&EnvValue::Str("horror".into())));
                    }
                    other => panic!("expected heal nest, got {other:?}"),
                }
            }
            other => panic!("expected ask, got {other:?}"),
        }

        let rh = load_ability_json(RED_HERRING_12161_REVELATION_JSON).expect("12161");
        match &rh.effects.steps[0] {
            EffIr::If { pred, then, else_branch } => {
                assert_eq!(
                    pred.normalize(),
                    Cond::Tagged(CondTagged::Cmp {
                        left: Val::Char {
                            of: Box::new(Val::entity(EntityRef::Controller)),
                            name: CharName::Clues,
                        },
                        op: CmpOp::Ge,
                        right: Val::lit_int(2),
                    })
                );
                match then.as_ref() {
                    EffIr::Flow { env, .. } => {
                        assert_eq!(env.get("difficulty"), Some(&EnvValue::Int(4)))
                    }
                    other => panic!("expected nest4, got {other:?}"),
                }
                match else_branch.as_ref() {
                    EffIr::Flow { env, .. } => {
                        assert_eq!(env.get("difficulty"), Some(&EnvValue::Int(2)))
                    }
                    other => panic!("expected nest2, got {other:?}"),
                }
            }
            other => panic!("expected if, got {other:?}"),
        }
        let st7 = load_eff_json(RED_HERRING_12161_ST7_ON_FAIL_JSON).expect("st7");
        assert!(matches!(&st7.steps[0], EffIr::Seq(xs) if xs.len() == 2));

        let ar = load_ability_json(ASHEN_REBIRTH_12176_REVELATION_JSON).expect("12176");
        match &ar.effects.steps[0] {
            EffIr::Flow { env, .. } => {
                        assert_eq!(env.get("difficulty"), Some(&EnvValue::Int(4)))
                    }
            other => panic!("expected nest, got {other:?}"),
        }
        let ar_st7 = load_eff_json(ASHEN_REBIRTH_12176_ST7_ON_FAIL_JSON).expect("ar st7");
        assert!(matches!(&ar_st7.steps[0], EffIr::Ask { .. }));
    }

    #[test]
    fn b10_cosmos_bottle_southside_cloak_knight_load() {
        let cosmos = load_ability_json(WILL_OF_THE_COSMOS_12066_PLAY_JSON).expect("12066");
        assert_eq!(cosmos.ability_kind, AbilityKind::Play);
        match &cosmos.effects.steps[0] {
            EffIr::Seq(xs) => assert_eq!(xs.len(), 3),
            other => panic!("expected seq, got {other:?}"),
        }

        let bottle = load_ability_json(BROKEN_BOTTLE_12086_ACTION_JSON).expect("12086");
        match &bottle.effects.steps[0] {
            EffIr::Flow { env, inserts: _inserts, .. } => {
                // was seq.action.fight + ST.7 → skill_test leaf
                let _ = &_inserts;
                assert_eq!(env.get("skill_modifier"), Some(&EnvValue::Int(1)));
            }
            other => panic!("expected fight nest, got {other:?}"),
        }
        let b_st7 = load_eff_json(BROKEN_BOTTLE_12086_ST7_ON_SUCCESS_JSON).expect("bottle st7");
        assert!(matches!(&b_st7.steps[0], EffIr::Ask { .. }));

        let south = load_ability_json(SOUTHSIDE_12153_ACTION_JSON).expect("12153");
        assert!(south.costs.steps().is_empty());
        match &south.effects.steps[0] {
            EffIr::Ask { kind, .. } => assert_eq!(kind, "assign_amount"),
            other => panic!("expected ask, got {other:?}"),
        }

        let cloak = load_ability_json(CLOAK_OF_RESONANCE_12058_REACTION_JSON).expect("12058");
        assert_eq!(cloak.hook.slot, HookSlot::Simultaneous);
        assert_eq!(cloak.costs, PayBody::one(pay_exhaust_source()));
        assert_eq!(
            cloak.condition.normalize(),
            Cond::all(vec![
                Cond::eq(Val::step(StepField::Target), Val::entity(EntityRef::Source)),
                Cond::Tagged(CondTagged::Cmp {
                    left: Val::step(StepField::Horror),
                    op: CmpOp::Gt,
                    right: Val::lit_int(0),
                }),
            ])
        );

        let knight = load_ability_json(QUEENS_KNIGHT_12177_FORCED_JSON).expect("12177");
        assert_eq!(knight.hook.flow_id, "seq.effect.deal");
        match &knight.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.effect.deal");
                assert_eq!(env.get("target"), Some(&EnvValue::Str("elokoss".into())))
            }
            other => panic!("expected take_damage flow, got {other:?}"),
        }

        for json in [
            DOWNTOWN_12146_REACTION_JSON,
            WILL_OF_THE_COSMOS_12066_PLAY_JSON,
            CLOAK_OF_RESONANCE_12058_REACTION_JSON,
        ] {
            let spec = load_ability_json(json).unwrap();
            let again = serde_json::to_string(&spec).unwrap();
            assert_eq!(load_ability_json(&again).unwrap(), spec);
        }
    }

    #[test]
    fn b11_gold_bug_mutated_shove_load() {
        let rev = load_ability_json(GOLD_BUG_12098_REVELATION_JSON).expect("12098 rev");
        match &rev.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.zone.move");
                assert_eq!(
                    env.get("to"),
                    Some(&EnvValue::Val(Val::threat_area_of(Val::entity(EntityRef::Controller))))
                );
            }
            other => panic!("expected nest, got {other:?}"),
        }
        let act = load_ability_json(GOLD_BUG_12098_ACTION_JSON).expect("12098 act");
        match &act.effects.steps[0] {
            EffIr::Flow { env, .. } => {
                assert_eq!(env.get("to"), Some(&EnvValue::Str("controller_deck".into())));
                assert_eq!(env.get("shuffle"), Some(&EnvValue::Str("true".into())));
            }
            other => panic!("expected nest, got {other:?}"),
        }

        let muta = load_ability_json(MUTATED_12131_REVELATION_JSON).expect("12131");
        match &muta.effects.steps[0] {
            EffIr::If { pred, then, else_branch } => {
                assert_eq!(
                    pred.normalize(),
                    Cond::Tagged(CondTagged::Cmp {
                        left: Val::Count {
                            set: SetSpec::matching_at(FilterEntity::Enemy, Some(Val::location_of(Val::entity(EntityRef::Controller)))),
                        },
                        op: CmpOp::Ge,
                        right: Val::lit_int(1),
                    })
                );
                match then.as_ref() {
                    EffIr::Flow { env, .. } => {
                        assert_eq!(env.get("difficulty"), Some(&EnvValue::Int(4)))
                    }
                    other => panic!("expected nest4, got {other:?}"),
                }
                match else_branch.as_ref() {
                    EffIr::Flow { env, .. } => {
                        assert_eq!(env.get("difficulty"), Some(&EnvValue::Int(2)))
                    }
                    other => panic!("expected nest2, got {other:?}"),
                }
            }
            other => panic!("expected if, got {other:?}"),
        }
        assert!(matches!(&load_eff_json(MUTATED_12131_ST7_ON_FAIL_JSON).unwrap().steps[0], EffIr::Ask { .. }
        ));

        let shove = load_ability_json(SHOVE_OFF_12079_PLAY_JSON).expect("12079");
        match &shove.effects.steps[0] {
            EffIr::Flow { .. } => {}
            other => panic!("expected evade skill_test, got {other:?}"),
        }
        assert!(matches!(&load_eff_json(SHOVE_OFF_12079_ST7_ON_SUCCESS_JSON).unwrap().steps[0], EffIr::Flow { .. }
        ));
    }

    #[test]
    fn b11_flashlight_dissonance_torment_elokoss_load() {
        let light = load_ability_json(HAND_CRANK_FLASHLIGHT_12088_ACTION_JSON).expect("12088");
        match &light.effects.steps[0] {
            EffIr::Flow { env, inserts: _inserts, .. } => {
                // was seq.action.investigate + ST.7 → skill_test leaf
                let _ = &_inserts;
                assert_eq!(env.get("skill_modifier"), Some(&EnvValue::Int(1)));
            }
            other => panic!("expected investigate flow, got {other:?}"),
        }
        assert!(matches!(&load_eff_json(HAND_CRANK_FLASHLIGHT_12088_ST7_ON_SUCCESS_JSON).unwrap().steps[0], EffIr::Ask { .. }
        ));

        let diss = load_ability_json(DISSONANCE_12194_REVELATION_JSON).expect("12194");
        match &diss.effects.steps[0] {
            EffIr::Flow { env, .. } => {
                assert_eq!(env.get("difficulty"), Some(&EnvValue::Int(3)));
            }
            other => panic!("expected skill_test flow, got {other:?}"),
        }
        let diss_st7 = load_eff_json(DISSONANCE_12194_ST7_ON_FAIL_JSON).unwrap();
        assert!(matches!(&diss_st7.steps[0], EffIr::Seq(xs) if xs.len() == 2));

        let tor = load_ability_json(TORMENT_12195_REVELATION_JSON).expect("12195");
        assert_eq!(tor.ability_kind, AbilityKind::Revelation);
        assert!(matches!(&load_eff_json(TORMENT_12195_ST7_ON_FAIL_JSON).unwrap().steps[0], EffIr::Ask { .. }
        ));

        let elo = load_ability_json(ELOKOSS_12179B_FORCED_JSON).expect("12179b");
        assert_eq!(elo.hook.flow_id, "seq.effect.evade");
        assert_eq!(
            elo.condition.normalize(),
            Cond::eq(Val::step(StepField::Subject), Val::entity(EntityRef::Source))
        );
        match &elo.effects.steps[0] {
            EffIr::Seq(xs) => {
                assert_eq!(xs.len(), 2);
                match &xs[0] {
                    EffIr::Flow { flow_id, .. } => assert_eq!(flow_id, "seq.effect.ready"),
                    other => panic!("expected ready flow, got {other:?}"),
                }
            }
            other => panic!("expected seq, got {other:?}"),
        }

        for json in [
            GOLD_BUG_12098_REVELATION_JSON,
            MUTATED_12131_REVELATION_JSON,
            ELOKOSS_12179B_FORCED_JSON,
        ] {
            let spec = load_ability_json(json).unwrap();
            let again = serde_json::to_string(&spec).unwrap();
            assert_eq!(load_ability_json(&again).unwrap(), spec);
        }
    }

        #[test]
    fn b12_counterattack_sledge_decisive_load() {
        let ca = load_ability_json(COUNTERATTACK_12026_PLAY_JSON).expect("12026");
        assert_eq!(ca.hook.slot, HookSlot::Simultaneous);
        assert_eq!(
            ca.condition.normalize(),
            Cond::eq(
                Val::location_of(Val::step(StepField::Target)),
                Val::location_of(Val::entity(EntityRef::Controller)),
            )
        );
        match &ca.effects.steps[0] {
            EffIr::Seq(xs) => {
                assert_eq!(xs.len(), 2);
                match &xs[0] {
                    EffIr::Flow { flow_id, .. } => {
                        assert_eq!(flow_id, "seq.interrupt.cancel")
                    }
                    other => panic!("expected cancel, got {other:?}"),
                }
            }
            other => panic!("expected seq, got {other:?}"),
        }

        let s0 = load_ability_json(SLEDGEHAMMER_12028_ACTION_JSON).expect("12028a");
        match &s0.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.action.fight");
                assert_eq!(env.get("damage_bonus"), Some(&EnvValue::Int(1)))
            }
            other => panic!("expected nest, got {other:?}"),
        }
        let s1 = load_ability_json(SLEDGEHAMMER_12028_ACTION_HEAVY_JSON).expect("12028b");
        assert!(s1.costs.steps().is_empty());
        match &s1.effects.steps[0] {
            EffIr::Flow { env, inserts, .. } => {
                assert_eq!(env.get("skill_modifier"), Some(&EnvValue::Int(3)));
                assert!(skill_test_insert_body(inserts, SkillTestInsertAt::InSt7Batch).is_some());
            }
            other => panic!("expected skill_test, got {other:?}"),
        }
        assert!(matches!(&load_eff_json(SLEDGEHAMMER_12028_ST7_ON_SUCCESS_JSON).unwrap().steps[0], EffIr::Ask { .. }
        ));

        let ds = load_ability_json(DECISIVE_STRIKE_12055_PLAY_JSON).expect("12055");
        match &ds.effects.steps[0] {
            EffIr::Flow { env, inserts, .. } => {
                assert_eq!(env.get("skill_modifier"), Some(&EnvValue::Int(2)));
                assert_eq!(env.get("damage_bonus"), Some(&EnvValue::Int(1)));
                assert!(skill_test_insert_body(inserts, SkillTestInsertAt::InSt7Batch).is_some());
            }
            other => panic!("expected nest, got {other:?}"),
        }
        assert!(matches!(&load_eff_json(DECISIVE_STRIKE_12055_ST7_ON_SUCCESS_JSON).unwrap().steps[0], EffIr::Flow { .. }
        ));
    }

    #[test]
    fn b12_jumpsuit_french_culvert_aerial_load() {
        let jump = load_ability_json(JUMPSUIT_12075_FREE_JSON).expect("12075");
        assert_eq!(jump.ability_kind, AbilityKind::Free);
        match &jump.effects.steps[0] {
            EffIr::Seq(xs) => assert_eq!(xs.len(), 2),
            other => panic!("expected seq, got {other:?}"),
        }

        let fh = load_ability_json(FRENCH_HILL_12154_ACTION_JSON).expect("12154");
        match &fh.effects.steps[0] {
            EffIr::Ask { kind, .. } => assert_eq!(kind, "discard_select"),
            other => panic!("expected ask, got {other:?}"),
        }

        let culvert = load_ability_json(SEWER_CULVERT_12182_ACTION_JSON).expect("12182");
        match &culvert.effects.steps[0] {
            EffIr::Flow { flow_id, .. } => assert_eq!(flow_id, "seq.effect.resign"),
            other => panic!("expected resign nest, got {other:?}"),
        }

        let aerial = load_ability_json(AERIAL_PURSUIT_12163_REVELATION_JSON).expect("12163");
        match &aerial.effects.steps[0] {
            EffIr::Seq(xs) => {
                assert_eq!(xs.len(), 3);
                match &xs[0] {
                    EffIr::Flow { flow_id, env, .. } => {
                        assert_eq!(flow_id, "seq.effect.register");
                        assert_eq!(
                            env.get("template"),
                            Some(&EnvValue::Str("keyword_surge".into()))
                        );
                    }
                    other => panic!("expected surge, got {other:?}"),
                }
            }
            other => panic!("expected seq, got {other:?}"),
        }

        for json in [
            COUNTERATTACK_12026_PLAY_JSON,
            JUMPSUIT_12075_FREE_JSON,
            SEWER_CULVERT_12182_ACTION_JSON,
        ] {
            let spec = load_ability_json(json).unwrap();
            let again = serde_json::to_string(&spec).unwrap();
            assert_eq!(load_ability_json(&again).unwrap(), spec);
        }
    }

        #[test]
    fn b13_m1903_evils_extraplanar_hunter_load() {
        let gun = load_ability_json(M1903_12045_ACTION_JSON).expect("12045");
        assert_eq!(
            gun.costs,
            PayBody::one(pay_spend_token("ammo", 1))
        );
        match &gun.effects.steps[0] {
            EffIr::Flow { env, .. } => {
                assert_eq!(env.get("skill"), Some(&EnvValue::Str("agility".into())));
                assert_eq!(
                    env.get("damage_bonus_gate"),
                    Some(&EnvValue::Str("target_exhausted".into()))
                );
            }
            other => panic!("expected nest, got {other:?}"),
        }

        let evils = load_ability_json(EMERGENT_EVILS_12135_ACTION_JSON).expect("12135");
        match &evils.effects.steps[0] {
            EffIr::Flow { flow_id, env, .. } => {
                assert_eq!(flow_id, "seq.effect.resign");
                assert_eq!(
                    env.get("investigator"),
                    Some(&EnvValue::Str("each_investigator".into()))
                );
            }
            other => panic!("expected resign, got {other:?}"),
        }

        let extra = load_ability_json(EXTRAPLANAR_VISIONS_12127_REVELATION_JSON).expect("12127");
        match &extra.effects.steps[0] {
            EffIr::Ask { cont, .. } => match cont.as_ref() {
                EffIr::Flow { env, .. } => assert_eq!(
                    env.get("difficulty_source"),
                    Some(&EnvValue::Val(Val::Count { set: SetSpec::CardsInHandOf(Box::new(Val::entity(EntityRef::Controller))) }))
                ),
                other => panic!("expected nest, got {other:?}"),
            },
            other => panic!("expected ask, got {other:?}"),
        }
        assert!(matches!(&load_eff_json(EXTRAPLANAR_VISIONS_12127_ST7_ON_FAIL_JSON).unwrap().steps[0], EffIr::Seq(xs) if xs.len() == 2
        ));

        let hunt = load_ability_json(HUNTERS_INSTINCT_12074_REACTION_JSON).expect("12074");
        assert_eq!(hunt.hook.flow_id, "seq.engage");
        assert!(hunt.costs.steps().iter().any(|c| c == &pay_exhaust_source()));
    }

    #[test]
    fn b13_cracks_sewer_arcane_load() {
        let c37 = load_ability_json(THROUGH_THE_CRACKS_12037_PLAY_JSON).expect("12037");
        match &c37.effects.steps[0] {
            EffIr::Flow { env, inserts: _inserts, .. } => {
                // was seq.action.evade + ST.7 → skill_test leaf
                let _ = &_inserts;
                assert_eq!(env.get("skill_modifier_max"), Some(&EnvValue::Int(3)));
            }
            other => panic!("expected evade, got {other:?}"),
        }
        let c41 = load_ability_json(THROUGH_THE_CRACKS_12041_PLAY_JSON).expect("12041");
        match &c41.effects.steps[0] {
            EffIr::Flow { env, inserts: _inserts, .. } => {
                // was seq.action.evade + ST.7 → skill_test leaf
                let _ = &_inserts;
                assert_eq!(env.get("skill_modifier_per_clue"), Some(&EnvValue::Int(2)));
                assert_eq!(env.get("skill_modifier_max"), Some(&EnvValue::Int(6)));
            }
            other => panic!("expected evade flow, got {other:?}"),
        }
        assert!(matches!(&load_eff_json(THROUGH_THE_CRACKS_12037_ST7_ON_SUCCESS_JSON).unwrap().steps[0], EffIr::Ask { .. }
        ));

        let sewer = load_ability_json(SEWER_TUNNELS_12183_FORCED_JSON).expect("12183");
        assert_eq!(
            sewer.condition.normalize(),
            Cond::eq(
                Val::step(StepField::Destination),
                Val::location_of(Val::entity(EntityRef::Source)),
            )
        );
        match &sewer.effects.steps[0] {
            EffIr::Flow { env, .. } => assert_eq!(
                env.get("mode"),
                Some(&EnvValue::Str("discard_until_enemy_then_draw".into()))
            ),
            other => panic!("expected nest, got {other:?}"),
        }

        let lock = load_ability_json(ARCANE_LOCK_12157_REVELATION_JSON).expect("12157 rev");
        match &lock.effects.steps[0] {
            EffIr::Seq(xs) => assert_eq!(xs.len(), 2),
            other => panic!("expected seq, got {other:?}"),
        }
        let lock_a = load_ability_json(ARCANE_LOCK_12157_ACTION_JSON).expect("12157 act");
        assert!(matches!(&lock_a.effects.steps[0], EffIr::Ask { .. }));
        assert!(matches!(&load_eff_json(ARCANE_LOCK_12157_ST7_ON_SUCCESS_JSON).unwrap().steps[0], EffIr::Flow { .. }
        ));

        for json in [
            M1903_12045_ACTION_JSON,
            THROUGH_THE_CRACKS_12037_PLAY_JSON,
            SEWER_TUNNELS_12183_FORCED_JSON,
        ] {
            let spec = load_ability_json(json).unwrap();
            let again = serde_json::to_string(&spec).unwrap();
            assert_eq!(load_ability_json(&again).unwrap(), spec);
        }
    }

    #[test]
    fn bank_job_10069_play_loads_additional_action_in_costs() {
        let spec = load_ability_json(BANK_JOB_10069_PLAY_JSON).expect("double play");
        assert_eq!(spec.ability_id, "play:0");
        assert_eq!(spec.ability_kind, AbilityKind::Play);
        assert_eq!(spec.hook.flow_id, "seq.ability.resolve");
        assert_eq!(spec.hook.slot, HookSlot::Resolve);
        // Printed resource 2 + FAQ 1.6 additional-to-play action 1.
        // Play channel's own 1 action is NOT represented here.
        assert_eq!(
            spec.costs,
            PayBody::one(pay_spend_action(1))
        );
        match &spec.effects.steps[0] {
            EffIr::Ask {
                ask_id,
                kind,
                bind_key,
                cont,
                ..
            } => {
                assert_eq!(ask_id, "10069:distribute_resources");
                assert_eq!(kind, "assign_amount");
                assert_eq!(bind_key, "resource_shares");
                match cont.as_ref() {
                    EffIr::Flow { flow_id, env, .. } => {
                        assert_eq!(flow_id, "seq.effect.gain_resource");
                        assert_eq!(env.get("amount"), Some(&EnvValue::Int(8)));
                        assert_eq!(
                            env.get("investigator"),
                            Some(&EnvValue::Str("memory:resource_shares".into()))
                        );
                    }
                    other => panic!("expected nest cont, got {other:?}"),
                }
            }
            other => panic!("expected ask, got {other:?}"),
        }

        let again = serde_json::to_string(&spec).unwrap();
        let spec2 = load_ability_json(&again).unwrap();
        assert_eq!(spec, spec2);
    }

    #[test]
    fn rejects_sugar_trigger_field() {
        let bad = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.skill_test",
    "slot": "ST_6_DETERMINE"
  },
  "condition": {
    "all": [
      { "success": true },
      { "test_kind": "investigation" }
    ]
  },
  "limit": {
    "once_per": "round"
  },
  "trigger": "After you successfully investigate",
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw.investigator",
        "env": {
          "amount": 1
        }
      }
    }
  ]
}"#;
        let err = load_ability_json(bad).unwrap_err();
        assert!(matches!(err, AbilityIrError::Serde(_)), "{err}");
    }

    #[test]
    fn rejects_legacy_cost_ast_shapes() {
        let mk = |cost: &str| {
            format!(
                r#"{{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {{ "flow_id": "seq.skill_test", "slot": "ST_6_DETERMINE" }},
  "condition": {{ "all": [ {{ "success": false }}, {{ "performing_is": "controller" }} ] }},
  "limit": "unlimited",
  "costs": [ {cost} ],
  "effects": [ {{ "flow": {{ "flow_id": "seq.draw.investigator", "env": {{ "amount": 1, "investigator": "controller" }} }} }} ]
}}"#
            )
        };
        // No second cost AST: sugar strings and old CostIr objects must fail.
        for bad in [
            r#""exhaust_self""#,
            r#""discard_self""#,
            r#"{ "exhaust": { "card": { "ref": "source" } } }"#,
            r#"{ "resource": { "amount": 1 } }"#,
            r#"{ "action": { "amount": 1 } }"#,
            r#"{ "spend_token": { "token": "ammo", "amount": 1 } }"#,
            // Spend envelope required — bare lose_* is the kernel, not Pay id.
            r#"{ "flow": { "flow_id": "seq.effect.lose_resources", "env": { "amount": 1, "investigator": "controller" } } }"#,
            r#"{ "flow": { "flow_id": "seq.effect.lose_action", "env": { "amount": 1, "investigator": "controller" } } }"#,
        ] {
            assert!(
                load_ability_json(&mk(bad)).is_err(),
                "legacy / bare-lose cost must not load: {bad}"
            );
        }
        // Reaction/free may still Pay spend_resources as perform-colon fee.
        let ok = load_ability_json(&mk(
            r#"{ "flow": { "flow_id": "seq.effect.spend_resources", "env": { "amount": 1, "investigator": "controller" } } }"#,
        ))
        .expect("perform spend_resources on reaction");
        assert_eq!(ok.costs, PayBody::one(pay_spend_resources(1)));

        // Play printed resource is channel — must not appear in AbilitySpec.costs.
        let play_res = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": { "flow_id": "seq.ability.resolve", "slot": "resolve" },
  "condition": { "always": null },
  "limit": "unlimited",
  "costs": [{ "flow": { "flow_id": "seq.effect.spend_resources", "env": { "amount": 2, "investigator": "controller" } } }],
  "effects": [{ "flow": { "flow_id": "seq.effect.gain_resource", "env": { "amount": 1, "investigator": "controller" } } }]
}"#;
        assert!(
            load_ability_json(play_res).is_err(),
            "play printed resource must not be AbilitySpec.costs"
        );
        let act_action = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": { "flow_id": "seq.ability.resolve", "slot": "resolve" },
  "condition": { "always": null },
  "limit": "unlimited",
  "costs": [{ "flow": { "flow_id": "seq.effect.spend_action", "env": { "amount": 1, "investigator": "controller" } } }],
  "effects": [{ "pass": null }]
}"#;
        assert!(
            load_ability_json(act_action).is_err(),
            "activate [action] must not be AbilitySpec.costs"
        );
    }

    #[test]
    fn rejects_legacy_st6_resolve_slot_name() {
        let bad = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.skill_test",
    "slot": "ST_6_RESOLVE_RESULT"
  },
  "condition": {
    "all": [
      { "success": true },
      { "test_kind": "investigation" }
    ]
  },
  "limit": {
    "once_per": "round"
  },
  "effects": [
    {
      "flow": {
        "flow_id": "seq.draw.investigator",
        "env": {}
      }
    }
  ]
}"#;
        assert_eq!(
            load_ability_json(bad),
            Err(AbilityIrError::LegacySt6ResolveName)
        );
    }

    #[test]
    fn rejects_card_local_nest_flow() {
        let bad = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.skill_test",
    "slot": "ST_6_DETERMINE"
  },
  "condition": {
    "success": true
  },
  "limit": {
    "once_per": "round"
  },
  "effects": [
    {
      "flow": {
        "flow_id": "seq.card.12004",
        "env": {}
      }
    }
  ]
}"#;
        let err = load_ability_json(bad).unwrap_err();
        assert!(matches!(err, AbilityIrError::NestFlowNotWhitelisted(_)));
    }

    #[test]
    fn rejects_from_action_condition_atom() {
        let bad = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.skill_test",
    "slot": "ST_6_DETERMINE"
  },
  "condition": {
    "from_action": "investigate"
  },
  "limit": {
    "once_per": "round"
  },
  "effects": [
    {
      "pass": null
    }
  ]
}"#;
        // Flat deny_unknown_fields OR untagged may fail at serde — either way load fails.
        assert!(load_ability_json(bad).is_err());
    }

    #[test]
    fn rejects_draw_template_sugar_effect() {
        let bad = r#"{
  "ability_id": "reaction:0",
  "ability_kind": "reaction",
  "hook": {
    "flow_id": "seq.skill_test",
    "slot": "ST_6_DETERMINE"
  },
  "condition": {
    "all": [
      { "success": true },
      { "test_kind": "investigation" }
    ]
  },
  "limit": {
    "once_per": "round"
  },
  "effects": [
    {
      "template": "draw",
      "amount": 1
    }
  ]
}"#;
        assert!(load_ability_json(bad).is_err());
    }

    #[test]
    fn rejects_effect_group_shell_at_ability_root() {
        // `{ "group": [...] }` is only for And/Then sides — not AbilitySpec.effectss.
        let bad = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "effects": {
    "group": [
      {
        "flow": {
          "flow_id": "seq.effect.gain_resource",
          "env": {
            "amount": 1,
            "investigator": "controller"
          }
        }
      }
    ]
  }
}"#;
        let err = load_ability_json(bad).expect_err("group shell at effect root");
        let msg = err.to_string();
        assert!(
            msg.contains("group") && msg.contains("shell"),
            "expected shell rejection, got {msg}"
        );
        assert!(load_eff_json(r#"{ "group": [{ "pass": null }] }"#).is_err());
    }

    #[test]
    fn rejects_bare_flow_object_as_effect() {
        // Single-flow must still be a one-item array — not a bare flow object.
        let bad = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "effects": {
    "flow": {
      "flow_id": "seq.effect.gain_resource",
      "env": {
        "amount": 1,
        "investigator": "controller"
      }
    }
  }
}"#;
        let err = load_ability_json(bad).expect_err("bare flow object");
        let msg = err.to_string();
        assert!(
            msg.contains("array") && msg.contains("bare"),
            "expected bare-flow rejection, got {msg}"
        );
        assert!(load_eff_json(
            r#"{ "flow": { "flow_id": "seq.effect.gain_resource", "env": { "amount": 1, "investigator": "controller" } } }"#
        )
        .is_err());
    }

    #[test]
    fn rejects_flow_skill_test_and_flow_on_success() {
        // Skill tests are `flow` `seq.skill_test`. The old `skill_test` constructor
        // and generic `flow.on_success` stay rejected.
        let as_flow = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": { "flow_id": "seq.ability.resolve", "slot": "resolve" },
  "condition": { "always": null },
  "limit": "unlimited",
  "effects": [{
    "flow": {
      "flow_id": "seq.skill_test",
      "env": {
        "skill": "agility",
        "difficulty": 2,
        "investigator": "controller"
      }
    }
  }]
}"#;
        let spec = load_ability_json(as_flow).expect("seq.skill_test is a flow");
        match &spec.effects.steps[0] {
            EffIr::Flow { flow_id, env, inserts } => {
                assert_eq!(flow_id, "seq.skill_test");
                assert_eq!(env.get("skill"), Some(&EnvValue::Str("agility".into())));
                assert!(inserts.is_empty());
            }
            other => panic!("expected flow seq.skill_test, got {other:?}"),
        }
        let old_leaf = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": { "flow_id": "seq.ability.resolve", "slot": "resolve" },
  "condition": { "always": null },
  "limit": "unlimited",
  "effects": [{
    "skill_test": {
      "flow_id": "seq.skill_test",
      "env": {
        "skill": "agility",
        "difficulty": 2,
        "investigator": "controller"
      }
    }
  }]
}"#;
        let err = load_ability_json(old_leaf).expect_err("skill_test constructor");
        let msg = err.to_string();
        assert!(
            msg.contains("skill_test") || msg.contains("unknown"),
            "expected old skill_test constructor rejection, got {msg}"
        );
        let on_flow = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": { "flow_id": "seq.ability.resolve", "slot": "resolve" },
  "condition": { "always": null },
  "limit": "unlimited",
  "effects": [{
    "flow": {
      "flow_id": "seq.effect.deal",
      "env": { "kind": "damage", "amount": 1, "investigator": "controller" },
      "on_success": [{ "pass": null }]
    }
  }]
}"#;
        assert!(
            load_ability_json(on_flow).is_err(),
            "generic flow.on_success must fail load"
        );
        let inserts_elsewhere = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": { "flow_id": "seq.ability.resolve", "slot": "resolve" },
  "condition": { "always": null },
  "limit": "unlimited",
  "effects": [{
    "flow": {
      "flow_id": "seq.effect.deal",
      "env": { "kind": "damage", "amount": 1, "target": "controller" },
      "inserts": [{ "at": "in_st_7_batch", "body": [{ "pass": null }] }]
    }
  }]
}"#;
        let inserts_err = load_ability_json(inserts_elsewhere).expect_err("inserts only on seq.skill_test");
        assert!(
            inserts_err.to_string().contains("inserts"),
            "expected inserts-only-on-skill-test rejection, got {inserts_err}"
        );
    }

    #[test]
    fn rejects_shroud_modifier_env_sugar() {
        // location −N shroud = Register FoldStat @ begin — ban env sugar.
        let json = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": { "flow_id": "seq.ability.resolve", "slot": "resolve" },
  "condition": { "always": null },
  "limit": "unlimited",
  "effects": [{
    "flow": {
      "flow_id": "seq.skill_test",
      "env": {
        "skill": "intellect",
        "test_kind": "investigation",
        "investigator": "controller",
        "location": "memory:picked_location",
        "shroud_modifier": -2
      }
    }
  }]
}"#;
        let err = load_ability_json(json).expect_err("shroud_modifier sugar");
        assert!(
            err.to_string().contains("shroud_modifier"),
            "expected shroud_modifier rejection, got {err}"
        );
    }

    #[test]
    fn rejects_elite_and_trait_exclude_filter_sugar() {
        // *non-[[Elite]]* = traits:{none:["Elite"]}; ban elite / trait_exclude.
        let elite = r#"{
  "ability_id": "free:0",
  "ability_kind": "free",
  "hook": { "flow_id": "seq.ability.resolve", "slot": "resolve" },
  "condition": { "always": null },
  "limit": "unlimited",
  "costs": [],
  "effects": [{
    "ask": {
      "ask_id": "x:enemy",
      "kind": "target_entity",
      "bind_key": "picked_enemy",
      "cont": { "pass": null },
      "candidates": {
        "filter": {
          "entity": "enemy",
          "elite": false
        }
      }
    }
  }]
}"#;
        assert!(
            load_ability_json(elite).is_err(),
            "elite bool filter sugar must fail load"
        );
        let exclude = r#"{
  "ability_id": "free:0",
  "ability_kind": "free",
  "hook": { "flow_id": "seq.ability.resolve", "slot": "resolve" },
  "condition": { "always": null },
  "limit": "unlimited",
  "costs": [],
  "effects": [{
    "ask": {
      "ask_id": "x:enemy",
      "kind": "target_entity",
      "bind_key": "picked_enemy",
      "cont": { "pass": null },
      "candidates": {
        "filter": {
          "entity": "enemy",
          "trait_exclude": ["Elite"]
        }
      }
    }
  }]
}"#;
        assert!(
            load_ability_json(exclude).is_err(),
            "trait_exclude twin-field sugar must fail load"
        );
    }

    #[test]
    fn rejects_register_string_value_sugar() {
        let json = r#"{
  "ability_id": "action:0",
  "ability_kind": "action",
  "hook": { "flow_id": "seq.ability.resolve", "slot": "resolve" },
  "condition": { "always": null },
  "limit": "unlimited",
  "costs": [],
  "effects": [{
    "flow": {
      "flow_id": "seq.effect.register",
      "env": {
        "bearer": "controller",
        "lifetime": "duration",
        "duration": "this_skill_test",
        "stat": "skill_value",
        "op": "add",
        "value": "agility"
      }
    }
  }]
}"#;
        let err = load_ability_json(json).expect_err("string value sugar");
        assert!(
            err.to_string().contains("value_bind"),
            "expected value_bind rejection, got {err}"
        );
    }

    #[test]
    fn rejects_buff_type_env_sugar() {
        // BuffType is Store discriminant — card IR expands FoldStat fields only.
        let json = r#"{
  "ability_id": "constant:0",
  "ability_kind": "constant",
  "hook": { "flow_id": "seq.ability.resolve", "slot": "resolve" },
  "condition": { "always": null },
  "limit": "unlimited",
  "costs": [],
  "effects": [{
    "flow": {
      "flow_id": "seq.effect.register",
      "env": {
        "bearer": "controller",
        "lifetime": "while_in_play",
        "buff_type": "modifier",
        "stat": "skill_combat",
        "op": "add",
        "value": 1
      }
    }
  }]
}"#;
        let err = load_ability_json(json).expect_err("buff_type sugar");
        assert!(
            err.to_string().contains("buff_type"),
            "expected buff_type rejection, got {err}"
        );
    }

    #[test]
    fn rejects_retired_take_horror_flow() {
        let json = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": { "flow_id": "seq.effect.move", "slot": "after", "timing_word": "after" },
  "condition": { "always": null },
  "limit": "unlimited",
  "costs": [],
  "effects": [{
    "flow": {
      "flow_id": "seq.effect.take_horror",
      "env": {
        "kind": "horror",
        "amount": 1,
        "target": "controller"
      }
    }
  }]
}"#;
        let err = load_ability_json(json).expect_err("retired take_horror");
        assert!(
            err.to_string().contains("seq.effect.take_horror")
                && err.to_string().contains("retired"),
            "expected retired take_horror rejection, got {err}"
        );
    }

    #[test]
    fn rejects_deal_target_with_investigator_axis() {
        let json = r#"{
  "ability_id": "forced:0",
  "ability_kind": "forced",
  "hook": { "flow_id": "seq.effect.move", "slot": "after", "timing_word": "after" },
  "condition": { "always": null },
  "limit": "unlimited",
  "costs": [],
  "effects": [{
    "flow": {
      "flow_id": "seq.effect.deal",
      "env": {
        "kind": "horror",
        "amount": 1,
        "target": "controller",
        "investigator": { "step": "subject" }
      }
    }
  }]
}"#;
        let err = load_ability_json(json).expect_err("investigator axis");
        assert!(
            err.to_string().contains("env.investigator"),
            "expected deal target+investigator rejection, got {err}"
        );
    }

    #[test]
    fn rejects_candidates_assigned_kind() {
        // Multi-target PI uses filter/any_of/options — no card-specific `assigned` kind.
        let json = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": { "flow_id": "seq.effect.deal", "slot": "simultaneous", "timing_word": "would" },
  "condition": { "always": null },
  "limit": "unlimited",
  "costs": [],
  "effects": [{
    "ask": {
      "ask_id": "t",
      "kind": "assign_amount",
      "bind_key": "shares",
      "candidates": { "assigned": { "step": "legs" } },
      "cont": {
        "flow": {
          "flow_id": "seq.effect.cancel_damage_horror",
          "env": { "max_total": 5 }
        }
      }
    }
  }]
}"#;
        let err = load_ability_json(json).expect_err("assigned candidates kind");
        assert!(
            err.to_string().contains("assigned") || err.to_string().to_lowercase().contains("unknown"),
            "expected unknown candidates.assigned rejection, got {err}"
        );
    }

    #[test]
    fn rejects_amount_leg_in_subjects() {
        // subjects = recipients; assigned-amount PI must read step.legs (points).
        let json = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "play_form": "fast_timing",
  "hook": { "flow_id": "seq.effect.deal", "slot": "simultaneous", "timing_word": "would" },
  "condition": { "always": null },
  "limit": "unlimited",
  "costs": [],
  "effects": [{
    "ask": {
      "ask_id": "t",
      "kind": "assign_amount",
      "bind_key": "shares",
      "candidates": { "filter": { "entity": "amount_leg", "in": { "step": "subjects" } } },
      "cont": {
        "flow": {
          "flow_id": "seq.effect.cancel_damage_horror",
          "env": { "max_total": 5 }
        }
      }
    }
  }]
}"#;
        let err = load_ability_json(json).expect_err("amount_leg in subjects");
        assert!(
            err.to_string().contains("subjects") && err.to_string().contains("amount"),
            "expected amount_leg subjects rejection, got {err}"
        );
    }

    #[test]
    fn rejects_this_skill_test_register_before_skill_test() {
        let json = r#"{
          "ability_id": "play:0",
          "ability_kind": "play",
          "hook": { "flow_id": "seq.ability.resolve", "slot": "resolve" },
          "condition": { "always": null },
          "limit": "unlimited",
          "costs": [],
          "effects": [
            {
              "seq": [
                {
                  "flow": {
                    "flow_id": "seq.effect.register",
                    "env": {
                      "bearer": "controller",
                      "lifetime": "duration",
                      "duration": "this_skill_test",
                      "plan_kind": "attack_damage",
                      "op": "add",
                      "value": 1
                    }
                  }
                },
                {
                  "flow": {
                    "flow_id": "seq.skill_test",
                    "env": { "skill": "combat" }
                  }
                }
              ]
            }
          ]
        }"#;
        let err = load_ability_json(json).unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("after_st_1_frame") || msg.contains("prior Seq sibling"),
            "expected dangling-this ban, got {msg}"
        );
    }

    #[test]
    fn rejects_skill_test_wrong_flow_id() {
        // Inserts belong only on `seq.skill_test`. A deal flow with skill-test inserts is not a test.
        let json = r#"{
          "ability_id": "play:0",
          "ability_kind": "play",
          "hook": { "flow_id": "seq.ability.resolve", "slot": "resolve" },
          "condition": { "always": null },
          "limit": "unlimited",
          "costs": [],
          "effects": [
            {
              "flow": {
                "flow_id": "seq.effect.deal",
                "env": {
                  "kind": "damage",
                  "amount": 1,
                  "target": "controller"
                },
                "inserts": [{ "at": "in_st_7_batch", "body": [{ "pass": null }] }]
              }
            }
          ]
        }"#;
        let err = load_ability_json(json).unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("inserts") && msg.contains("seq.skill_test"),
            "expected inserts lock, got {msg}"
        );
    }

    #[test]
    fn rejects_attack_skill_test_without_enemy_target() {
        let json = r#"{
          "ability_id": "play:0",
          "ability_kind": "play",
          "hook": { "flow_id": "seq.ability.resolve", "slot": "resolve" },
          "condition": { "always": null },
          "limit": "unlimited",
          "costs": [],
          "effects": [{
            "flow": {
              "flow_id": "seq.skill_test",
              "env": {
                "skill": "combat",
                "test_kind": "attack",
                "investigator": "controller"
              }
            }
          }]
        }"#;
        let err = load_ability_json(json).unwrap_err();
        assert!(
            err.to_string().contains("env.enemy") || err.to_string().contains("implicit"),
            "expected missing attack target ban, got {err}"
        );
    }


    #[test]
    fn rejects_attack_damage_bonus_this_test_factory_sugar() {
        let bad = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": { "flow_id": "seq.ability.resolve", "slot": "resolve" },
  "condition": { "always": null },
  "limit": "unlimited",
  "effects": [{
    "flow": {
      "flow_id": "seq.effect.register",
      "env": {
        "template": "attack_damage_bonus_this_test",
        "amount": 2,
        "bearer": "controller"
      }
    }
  }]
}"#;
        let err = load_ability_json(bad).expect_err("factory sugar");
        assert!(
            err.to_string().contains("attack_damage") || err.to_string().contains("expand"),
            "expected expand Fold rejection, got {err}"
        );
    }

    #[test]
    fn rejects_controller_location_env_sugar() {
        let bad = r#"{
          "ability_id": "play:0",
          "ability_kind": "play",
          "hook": { "flow_id": "seq.ability.resolve", "slot": "resolve" },
          "condition": { "always": null },
          "limit": "unlimited",
          "effects": [
            {
              "flow": {
                "flow_id": "seq.effect.discover_clue",
                "env": {
                  "amount": 1,
                  "investigator": "controller",
                  "location": "controller_location"
                }
              }
            }
          ]
        }"#;
        assert!(
            load_ability_json(bad).is_err(),
            "controller_location env sugar must fail"
        );
        let ok = r#"{
          "ability_id": "play:0",
          "ability_kind": "play",
          "hook": { "flow_id": "seq.ability.resolve", "slot": "resolve" },
          "condition": { "always": null },
          "limit": "unlimited",
          "effects": [
            {
              "flow": {
                "flow_id": "seq.effect.discover_clue",
                "env": {
                  "amount": 1,
                  "investigator": "controller",
                  "location": { "location_of": { "ref": "controller" } }
                }
              }
            }
          ]
        }"#;
        load_ability_json(ok).expect("location_of Val ok");
    }


    #[test]
    fn rejects_candidates_spec_phrase_dsl() {
        let bad = r#"{
          "ability_id": "play:0",
          "ability_kind": "play",
          "hook": { "flow_id": "seq.ability.resolve", "slot": "resolve" },
          "condition": { "always": null },
          "limit": "unlimited",
          "effects": [
            {
              "ask": {
                "ask_id": "x:enemy",
                "kind": "target_entity",
                "candidates_spec": "enemy_at:controller_location",
                "bind_key": "picked",
                "cont": { "pass": null }
              }
            }
          ]
        }"#;
        assert!(
            load_ability_json(bad).is_err(),
            "phrase candidates_spec must be rejected"
        );
        let ok = r#"{
          "ability_id": "play:0",
          "ability_kind": "play",
          "hook": { "flow_id": "seq.ability.resolve", "slot": "resolve" },
          "condition": { "always": null },
          "limit": "unlimited",
          "effects": [
            {
              "ask": {
                "ask_id": "x:enemy",
                "kind": "target_entity",
                "candidates": {
                  "filter": {
                    "entity": "enemy",
                    "at": { "location_of": { "ref": "controller" } }
                  }
                },
                "bind_key": "picked",
                "cont": { "pass": null }
              }
            }
          ]
        }"#;
        load_ability_json(ok).expect("structured candidates ok");
    }

    #[test]
    fn effect_body_accepts_steps_array() {
        let ok = r#"{
  "ability_id": "play:0",
  "ability_kind": "play",
  "hook": {
    "flow_id": "seq.ability.resolve",
    "slot": "resolve"
  },
  "condition": {
    "always": null
  },
  "limit": "unlimited",
  "effects": [
    {
      "pass": null
    },
    {
      "flow": {
        "flow_id": "seq.effect.gain_resource",
        "env": {
          "amount": 1,
          "investigator": "controller"
        }
      }
    }
  ]
}"#;
        let spec = load_ability_json(ok).expect("steps array");
        assert_eq!(spec.effects.steps.len(), 2);
        assert!(matches!(spec.effects.steps[0], EffIr::Pass));
    }

    #[test]
    fn round_trip_joe_json_shape() {
        let spec = load_ability_json(JOE_12004_REACTION_JSON).unwrap();
        let again = serde_json::to_string(&spec).unwrap();
        let wire: serde_json::Value = serde_json::from_str(&again).unwrap();
        assert!(wire["effects"].is_array(), "effect always array");
        assert_eq!(wire["effects"].as_array().unwrap().len(), 1);
        assert!(wire["effects"][0].get("flow").is_some());
        let spec2 = load_ability_json(&again).unwrap();
        assert_eq!(spec, spec2);
    }

    #[test]
    fn forbidden_secrets_12126_revelation_loads() {
        let spec = load_ability_json(FORBIDDEN_SECRETS_12126_REVELATION_JSON).expect("load");
        assert_eq!(spec.ability_id, "revelation:0");
        assert_eq!(spec.ability_kind, AbilityKind::Revelation);
        assert_eq!(spec.hook.flow_id, "seq.enter_hand");
        assert_eq!(spec.hook.slot, HookSlot::Resolve);
        assert!(spec.hook.slot.to_timing_slot().is_some());
        assert!(spec.costs.steps().is_empty());

        match &spec.effects.steps[0] {
            EffIr::If {
                pred,
                then,
                else_branch,
            } => {
                let norm = pred.normalize();
                assert_eq!(
                    norm,
                    Cond::Tagged(CondTagged::Cmp {
                        left: Val::Char {
                            of: Box::new(Val::entity(EntityRef::Controller)),
                            name: CharName::Clues,
                        },
                        op: CmpOp::Eq,
                        right: Val::lit_int(0),
                    })
                );
                match then.as_ref() {
                    EffIr::Flow { flow_id, env, .. } => {
                        assert_eq!(flow_id, "seq.effect.register");
                        assert_eq!(
                            env.get("template"),
                            Some(&EnvValue::Str("keyword_surge".into()))
                        );
                    }
                    other => panic!("then nest register, got {other:?}"),
                }
                match else_branch.as_ref() {
                    EffIr::Flow { env, inserts, .. } => {
                        assert_eq!(env.get("skill"), Some(&EnvValue::Str("intellect".into())));
                        assert_eq!(env.get("difficulty"), Some(&EnvValue::Int(3)));
                        assert!(!env.contains_key("st7_plan"));
                        assert!(skill_test_insert_body(inserts, SkillTestInsertAt::InSt7Batch).is_some());
                    }
                    other => panic!("else nest skill_test, got {other:?}"),
                }
            }
            other => panic!("expected if, got {other:?}"),
        }
    }

    #[test]
    fn forbidden_secrets_12126_st7_ask_loads() {
        let eff = load_eff_json(FORBIDDEN_SECRETS_12126_ST7_FAIL_BY_EACH_JSON).expect("eff");
        match &eff.steps[0] {
            EffIr::Ask {
                ask_id,
                kind,
                bind_key,
                cont,
                ..
            } => {
                assert_eq!(ask_id, "12126:fail_by");
                assert_eq!(kind, "choice_must");
                assert_eq!(bind_key, "fail_by_choice");
                match cont.as_ref() {
                    EffIr::If { pred, then, else_branch } => {
                        let norm = pred.normalize();
                        assert_eq!(
                            norm,
                            Cond::eq(
                                Val::Memory {
                                    key: "fail_by_choice".into(),
                                },
                                Val::lit_str("clue"),
                            )
                        );
                        assert!(matches!(
                            then.as_ref(),
                            EffIr::Flow {
                                flow_id,
                                ..
                            } if flow_id == "seq.effect.place_clue"
                        ));
                        assert!(matches!(
                            else_branch.as_ref(),
                            EffIr::Flow {
                                flow_id,
                                ..
                            } if flow_id == "seq.effect.deal"
                        ));
                    }
                    other => panic!("ask cont if, got {other:?}"),
                }
            }
            other => panic!("expected ask, got {other:?}"),
        }
    }

    #[test]
    fn round_trip_12126_revelation_and_st7_eff() {
        let spec = load_ability_json(FORBIDDEN_SECRETS_12126_REVELATION_JSON).unwrap();
        let again = serde_json::to_string(&spec).unwrap();
        let spec2 = load_ability_json(&again).unwrap();
        assert_eq!(spec, spec2);

        let eff = load_eff_json(FORBIDDEN_SECRETS_12126_ST7_FAIL_BY_EACH_JSON).unwrap();
        let again_eff = serde_json::to_string(&eff).unwrap();
        let eff2 = load_eff_json(&again_eff).unwrap();
        assert_eq!(eff, eff2);
    }

    #[test]
    fn condition_audit_round_boundary_and_new_primitives() {
        // Round boundary is distinct from phase_boundary (phases can be skipped).
        for json in [
            RITUAL_SITE_01156_FORCED_JSON,
            THEYRE_GETTING_OUT_01107_FORCED_1_JSON,
            DISSONANT_VOICES_01165_FORCED_JSON,
            RELENTLESS_DARK_YOUNG_01179_FORCED_JSON,
        ] {
            let spec = load_ability_json(json).unwrap();
            assert_eq!(spec.hook.flow_id, "seq.framework.round_boundary");
            assert_eq!(spec.hook.slot, HookSlot::Simultaneous);
        }

        // Phase & turn hooks replaced placeholder seq.ability.resolve.
        assert_eq!(
            load_ability_json(ON_THE_LAM_01510_PLAY_JSON).unwrap().hook.flow_id,
            "seq.turn.begin"
        );
        assert_eq!(
            load_ability_json(MIND_WIPE_01568_PLAY_JSON).unwrap().hook.flow_id,
            "seq.framework.phase_boundary"
        );
        assert_eq!(
            load_ability_json(THEYRE_GETTING_OUT_01107_FORCED_0_JSON).unwrap().hook.flow_id,
            "seq.framework.phase_boundary"
        );
        assert_eq!(
            load_ability_json(WIZARD_OF_THE_ORDER_01170_FORCED_JSON).unwrap().hook.flow_id,
            "seq.framework.phase_boundary"
        );
        assert_eq!(
            load_ability_json(UMORDHOTH_01157_FORCED_JSON).unwrap().hook.flow_id,
            "seq.turn.end"
        );
        assert_eq!(
            load_ability_json(FROZEN_IN_FEAR_01164_FORCED_JSON).unwrap().hook.flow_id,
            "seq.turn.end"
        );

        // New primitives: TokenModifier, CharName::{Resources,Horror}, SetSpec::Matching, CandidateFilter fields.
        let sure = load_ability_json(SURE_GAMBLE_01556_PLAY_JSON).unwrap();
        assert!(format!("{sure:?}").contains("TokenModifier"));
        let debts = load_ability_json(HOSPITAL_DEBTS_01511_FORCED_JSON).unwrap();
        assert!(format!("{debts:?}").contains("Resources"));
        let necro_c1 = load_ability_json(NECRONOMICON_01509_CONSTANT_1_JSON).unwrap();
        assert!(format!("{necro_c1:?}").contains("Horror"));
        let byakhee = load_ability_json(SCREECHING_BYAKHEE_01175_CONSTANT_JSON).unwrap();
        assert!(format!("{byakhee:?}").contains("max_remaining_sanity: Some(4)"));
        let elusive = load_ability_json(ELUSIVE_01550_PLAY_JSON).unwrap();
        assert!(format!("{elusive:?}").contains("no_enemies: Some(true)"));
        let umor_act = load_ability_json(UMORDHOTH_01157_ACTION_JSON).unwrap();
        assert!(format!("{umor_act:?}").contains("card_code: Some(\"01117\")"));
    }

    #[test]
    fn if_at_and_would_listen_on_when_beat() {
        let dodge = load_ability_json(DODGE_01523_PLAY_JSON).expect("01523");
        assert_eq!(dodge.hook.slot, HookSlot::Simultaneous);
        assert!(!dodge.hook.slot.is_rewrite_head());
        assert_eq!(
            dodge.hook.slot.to_timing_slot(),
            Some(crate::seq::TimingSlot::When)
        );
        assert_eq!(dodge.hook.timing_word.as_deref(), Some("would"));
        assert_eq!(
            dodge.hook.timing_word_enum(),
            Some(crate::seq::TimingWord::Would)
        );

        let mut if_spec = dodge.clone();
        if_spec.hook.timing_word = Some("if".into());
        assert_eq!(if_spec.hook.slot, HookSlot::Simultaneous);
        assert_eq!(
            if_spec.hook.slot.to_timing_slot(),
            Some(crate::seq::TimingSlot::When)
        );
        assert_eq!(
            if_spec.hook.timing_word_enum(),
            Some(crate::seq::TimingWord::If)
        );
        assert!(!if_spec.hook.slot.is_rewrite_head());

        let parsed_if: HookSlot = serde_json::from_str("\"simultaneous\"").unwrap();
        let parsed_resolve: HookSlot = serde_json::from_str("\"resolve\"").unwrap();
        let parsed_after: HookSlot = serde_json::from_str("\"after\"").unwrap();
        assert_eq!(parsed_if, HookSlot::Simultaneous);
        assert_eq!(parsed_resolve, HookSlot::Resolve);
        assert_eq!(parsed_after, HookSlot::After);
        let legacy_if = load_ability_json(
            r#"{
              "ability_id":"forced:0",
              "ability_kind":"forced",
              "hook":{"flow_id":"seq.effect.deal","slot":"IF"},
              "condition":{"always":null},
              "limit":"unlimited",
              "costs":[],
              "effects":[{"pass":null}]
            }"#,
        )
        .unwrap();
        assert_eq!(legacy_if.hook.slot, HookSlot::Simultaneous);
        assert_eq!(legacy_if.hook.timing_word.as_deref(), Some("if"));
    }

    #[test]
    fn keyed_set_omits_entity_and_rejects_exclude_massive() {
        let keyed = load_ability_json(CUNNING_DISTRACTION_01578_PLAY_JSON).expect("01578 keyed");
        match &keyed.effects.steps[0] {
            EffIr::Flow { env, .. } => match env.get("enemy") {
                Some(EnvValue::Val(Val::EachIn(set))) => {
                    assert!(matches!(set.as_ref(), SetSpec::KeyedFilter(_)));
                }
                other => panic!("expected keyed each_in, got {other:?}"),
            },
            other => panic!("expected flow, got {other:?}"),
        }

        let repeated = r#"{
          "ability_id":"play:0","ability_kind":"play","action_type":"evade",
          "hook":{"flow_id":"seq.ability.resolve","slot":"resolve"},
          "condition":{"always":null},"limit":"unlimited","costs":[],
          "effects":[{"flow":{"flow_id":"seq.effect.evade","env":{
            "mode":"automatic",
            "enemy":{"each_in":{"matching":{"entity":"enemy","at":{"location_of":{"ref":"controller"}}}}},
            "investigator":"controller"
          }}}]
        }"#;
        let err = load_ability_json(repeated).expect_err("repeat entity");
        assert!(
            err.to_string().contains("matching.entity") || err.to_string().contains("enemy/investigator"),
            "{err}"
        );

        let massive_switch = r#"{
          "ability_id":"play:0","ability_kind":"play","action_type":"evade",
          "hook":{"flow_id":"seq.ability.resolve","slot":"resolve"},
          "condition":{"always":null},"limit":"unlimited","costs":[],
          "effects":[{"flow":{"flow_id":"seq.effect.evade","env":{
            "mode":"automatic",
            "enemy":{"each_in":{"at":{"location_of":{"ref":"controller"}},"exclude_massive":false}},
            "investigator":"controller"
          }}}]
        }"#;
        assert!(
            load_ability_json(massive_switch).is_err(),
            "exclude_massive must be rejected"
        );

        let keyed_under_target = r#"{
          "ability_id":"forced:0","ability_kind":"forced",
          "hook":{"flow_id":"seq.effect.deal","slot":"resolve"},
          "condition":{"always":null},"limit":"unlimited","costs":[],
          "effects":[{"flow":{"flow_id":"seq.effect.deal","env":{
            "kind":"damage","amount":1,
            "target":{"each_in":{"at":{"location_of":{"ref":"controller"}}}}
          }}}]
        }"#;
        assert!(
            load_ability_json(keyed_under_target).is_err(),
            "target seat must name matching.entity"
        );
    }
}
