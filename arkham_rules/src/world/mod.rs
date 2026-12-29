//! Authoritative Snapshot types — see docs/design/37-world-structure.md · 38.

use std::collections::BTreeMap;
use serde::{Deserialize, Serialize};

pub type CardId = String;
pub type RegionId = String;
pub type RegId = String;

/// Infinite token supply endpoint for `TransferToken` (07 Transfer-only).
pub const TOKEN_SUPPLY: &str = "$supply";

/// Snapshot = data ⊕ derived ⊕ run ⊕ gen.
///
/// **Data** = World_FP (38). **Board** = physical partition only — not the functional world.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Snapshot {
    pub data: Data,
    pub derived: Derived,
    pub run: Run,
    pub gen: u64,
}

/// Functional world (World_FP): Board × Facts × Constraints × Limits × Framework × Seats
/// (+ Audience, not CREATED).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Data {
    pub board: Board,
    pub facts: Facts,
    pub constraints: Constraints,
    pub limits: LimitStore,
    pub framework: Framework,
    /// Chaos bag + revealed working area (AHLP-26 P4).
    pub chaos_bag: crate::chaos::ChaosBag,
    /// Scenario / elder-sign symbol rows for ST.4 nest.
    pub symbol_table: crate::chaos::SymbolTable,
    /// Key = investigator card id.
    pub seats: BTreeMap<CardId, Seat>,
    /// Permission bypass — authoritative but never CREATED.
    pub audience: BTreeMap<CardId, Audience>,
    pub next_id: u64,
}

/// Physical partition only: Placement ∪ Measure ∪ Form (cards + regions).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Board {
    pub cards: BTreeMap<CardId, Card>,
    pub regions: BTreeMap<RegionId, Region>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Facts {
    pub relations: BTreeMap<RegId, Relation>,
    pub gains: BTreeMap<String, GainedCharacteristic>,
    pub chronicle: Chronicle,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Constraints {
    pub policies: BTreeMap<RegId, Policy>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Derived {
    pub index: RegIndex,
    pub feasibility: Feasibility,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Run {
    pub stack: Vec<Frame>,
    pub open_choice: Option<ChoiceState>,
    pub skill_tests: Vec<SkillTest>,
    /// Round FrameworkStep cursor + Player Window focus (AHLP-26 P3).
    pub framework: FrameworkCursor,
    pub memory: BTreeMap<String, BTreeMap<String, String>>,
    pub focus: Focus,
    pub timing_phase: String,
    /// Persisted dual-mode RNG stream state (carried inside every Save / Undo checkpoint).
    #[serde(default)]
    pub rng: crate::rng::RngState,
}

/// Control-plane round cursor (not Data.framework clock scalars).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct FrameworkCursor {
    pub step: String,
    pub round_number: i32,
    pub skip_mythos: bool,
    pub waiting_player_window: bool,
    pub pending_player_window: String,
    /// Player order for this round (Investigation / Mythos 1.4 / Enemy 3.3…).
    pub player_order: Vec<String>,
    /// Investigators still owed a turn this Investigation phase.
    pub investigators_remaining: Vec<String>,
    /// After an action: reopen before-action window when true; else auto 2.2.2.
    pub pending_action_loop: bool,
}

// —— Card / Region ——

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Card {
    pub id: CardId,
    pub definition_id: String,
    pub card_type: CardType,
    pub owner_id: String,
    pub controller_id: String,
    pub face: Face,
    pub exhausted: bool,
    pub connections: Vec<CardId>,
}

impl Default for Card {
    fn default() -> Self {
        Self {
            id: String::new(),
            definition_id: String::new(),
            card_type: CardType::Asset,
            owner_id: String::new(),
            controller_id: String::new(),
            face: Face::A,
            exhausted: false,
            connections: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Seat {
    pub actions_remaining: i32,
    pub eliminated: bool,
    pub resigned: bool,
}

impl Seat {
    pub fn fresh(actions: i32) -> Self {
        Self {
            actions_remaining: actions,
            eliminated: false,
            resigned: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardType {
    Investigator,
    Asset,
    Event,
    Skill,
    Enemy,
    Treachery,
    Location,
    Act,
    Agenda,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Face {
    A,
    B,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Region {
    pub id: RegionId,
    pub shape: RegionShape,
    pub host_card_id: String,
    /// Player-hosted regions (`resource_pool`). Never investigator CardId.
    pub host_player_id: String,
    pub place: String,
    pub card_ids: Vec<CardId>,
    pub token_stacks: BTreeMap<String, i32>,
    pub limbo_kind: LimboKind,
}

impl Default for Region {
    fn default() -> Self {
        Self {
            id: String::new(),
            shape: RegionShape::Flat,
            host_card_id: String::new(),
            host_player_id: String::new(),
            place: String::new(),
            card_ids: Vec::new(),
            token_stacks: BTreeMap::new(),
            limbo_kind: LimboKind::None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RegionShape {
    Deck,
    Flat,
    Bag,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LimboKind {
    #[default]
    #[serde(rename = "")]
    None,
    Resolving,
    Committed,
}

// —— Facts · Relations / Constraints · Policies ——

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "tag", rename_all = "snake_case")]
pub enum Subject {
    Bound { card_id: CardId },
    Matching {
        filter_id: String,
        filter_args: BTreeMap<String, String>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InfoShell {
    pub id: RegId,
    pub source_card_id: CardId,
    pub subject: Subject,
    pub lifetime: String,
    pub bound_id: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Relation {
    pub shell: InfoShell,
    pub body: RelationBody,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RelationBody {
    Engagement {
        enemy_id: String,
        investigator_id: String,
    },
    /// Hidden（隐秘）as-if：持有者侧能力合法性命题（常时生效 + 触发可行性读源）。
    /// Placement 仍在 HAND — **禁止**写威胁区 Placement；查询 overlay，非区划覆盖。
    HiddenAsIfBearer {
        card_id: String,
        /// Bearer investigator (drawer / controller while secret in hand).
        bearer_id: String,
    },
}

impl Relation {
    pub fn engagement(
        id: impl Into<String>,
        source_card_id: impl Into<String>,
        enemy_id: impl Into<String>,
        investigator_id: impl Into<String>,
    ) -> Self {
        let enemy = enemy_id.into();
        Self {
            shell: InfoShell {
                id: id.into(),
                source_card_id: source_card_id.into(),
                subject: Subject::Bound {
                    card_id: enemy.clone(),
                },
                lifetime: "while_in_play".into(),
                bound_id: String::new(),
            },
            body: RelationBody::Engagement {
                enemy_id: enemy,
                investigator_id: investigator_id.into(),
            },
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Policy {
    pub shell: InfoShell,
    pub body: PolicyBody,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PolicyBody {
    /// Query-station fold (`query_stat`); AmountPlan/Assign deferred.
    FoldStat { fold: ModifierPayload },
    /// Intent → Ok|Forbid door; Restrict ∪ Permit (38 v0.8).
    GuardIntent {
        polarity: GuardPolarity,
        gate: GatePayload,
    },
    DivertFlow { divert: DirectivePayload },
    OnTiming { on_timing: ListenerPayload },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PolicyKind {
    FoldStat,
    GuardIntent,
    DivertFlow,
    OnTiming,
}

impl PolicyBody {
    pub fn kind(&self) -> PolicyKind {
        match self {
            Self::FoldStat { .. } => PolicyKind::FoldStat,
            Self::GuardIntent { .. } => PolicyKind::GuardIntent,
            Self::DivertFlow { .. } => PolicyKind::DivertFlow,
            Self::OnTiming { .. } => PolicyKind::OnTiming,
        }
    }
}

/// Restrict = cannot / peril Forbid end; Permit = allow exception → Ok end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GuardPolarity {
    Restrict,
    Permit,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ModifierPayload {
    pub stat: String,
    pub op: String,
    pub value: i32,
    pub condition: String,
    pub plan_kind: String,
    pub apply_mode: String,
}

/// What class of Intent the guard matches — polarity lives on GuardIntent.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GatePayload {
    Draw { subject_id: String },
    Play { scope: GateScope },
    Trigger { scope: GateScope },
    CommitToTest { scope: GateScope },
    LeaveHand { subject_id: String },
    /// Permanent leave-play forbid (in-play → out-of-play matching set).
    LeavePlay { subject_id: String },
    DiscoverClue { subject_id: String },
    SpendClue { subject_id: String },
    /// Attack **target** subject (e.g. Aloof enemy cannot be attacked while unengaged).
    Attack { subject_id: String },
    /// Narrow location move (Buried Secrets etc.). Does **not** gate SwapPlaces.
    Move { subject_id: String },
    /// Cannot earn experience (Ascetic etc.) — Restrict at Award / earn entry.
    EarnXp { subject_id: String },
    /// GuardIntent **Permit**: expand damage/horror Assign candidates (Bodyguard…).
    /// Not an initiation gate — read by [`crate::damage::assign_candidates`].
    /// **Does not** override Direct pin: Direct Assign ignores AssignInclude
    /// (`self_deals` cannot split Direct cannot; 04015-class = post-Assign WOULD).
    AssignInclude {
        /// Card that may receive the assigned tokens (e.g. Bodyguard instance).
        subject_id: String,
        /// Ability controller (Bodyguard owner investigator).
        controller_id: String,
        /// `other_at_location` | `self_deals` (non-Direct only; see damage R1)
        expand_scope: String,
        /// `damage` | `horror` | `either`
        affliction: String,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "tag", rename_all = "snake_case")]
pub enum GateScope {
    Subject { subject_id: String },
    Peril {
        drawer_id: String,
        drawn_card_id: String,
        encounter_frame_id: String,
    },
    /// Play-source grant (08055): cards in this Board region may be played
    /// as if in hand. Bind `region_id` — not a separate as-if-hand PolicyBody.
    RegionSource { region_id: String },
}

impl GatePayload {
    pub fn kind_name(&self) -> &'static str {
        match self {
            Self::Draw { .. } => "draw",
            Self::Play { .. } => "play",
            Self::Trigger { .. } => "trigger",
            Self::CommitToTest { .. } => "commit_to_test",
            Self::LeaveHand { .. } => "leave_hand",
            Self::LeavePlay { .. } => "leave_play",
            Self::DiscoverClue { .. } => "discover_clue",
            Self::SpendClue { .. } => "spend_clue",
            Self::Attack { .. } => "attack",
            Self::Move { .. } => "move",
            Self::EarnXp { .. } => "earn_xp",
            Self::AssignInclude { .. } => "assign_include",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DirectivePayload {
    SkipAoo {
        #[serde(default)]
        drawer_id: String,
        #[serde(default)]
        drawn_card_id: String,
        #[serde(default)]
        subject_id: String,
    },
    SuppressAutoEngage {
        #[serde(default)]
        subject_id: String,
    },
    /// Expanded from keyword Aloof — skip auto-engage presence.
    /// Attack-target forbid is GuardIntent Attack, not this Divert.
    Aloof {
        #[serde(default)]
        subject_id: String,
    },
    /// Expanded from keyword Massive — virtual engage / never threat; not a keyword gate.
    Massive {
        #[serde(default)]
        subject_id: String,
    },
    /// **Deprecated / unused**: Permanent mounts LeavePlay Guard only (no Divert).
    /// Kept for serde stability; do not insert new rows.
    Permanent {
        #[serde(default)]
        subject_id: String,
    },
    /// Unique-title enter-play / displace / setup **conflict Divert**.
    Unique {
        #[serde(default)]
        subject_id: String,
    },
    /// Hidden E2 skip-public-reveal / G4 skip-spawn **Divert**.
    /// Leave-hand = GuardIntent LeaveHand; as-if = Proposition.
    Hidden {
        #[serde(default)]
        subject_id: String,
    },
    AssignConstraint {
        assign: AssignConstraintBody,
    },
    SkillRedirect {
        redirect_from: i32,
        redirect_to: i32,
        #[serde(default)]
        subject_id: String,
    },
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AssignConstraintBody {
    pub assign_op: String,
    pub assign_affliction: String,
    pub assign_direct_scope: String,
    pub assign_expand_scope: String,
    pub assign_trait: String,
    pub assign_amount: i32,
    pub assign_if_able: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ListenerPayload {
    pub timing: String,
    pub composition: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GainedCharacteristic {
    pub id: String,
    pub card_id: CardId,
    pub kind: String,
    pub characteristic_id: String,
    pub source_kind: String,
    pub lifetime: String,
}

// —— Chronicle / Audience / Framework / Limits ——

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Chronicle {
    pub log: Vec<LogEntry>,
    pub remembered: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogEntry {
    pub text: String,
    pub round: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Audience {
    HiddenAll,
    Controller,
    All,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Framework {
    pub round: i32,
    pub lead_investigator_id: String,
    pub active_investigator_id: String,
    pub current_act_id: String,
    pub current_agenda_id: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LimitStore {
    pub counters: BTreeMap<String, LimitCounter>,
    pub occupancies: BTreeMap<String, Occupancy>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LimitCounter {
    pub limit_key: String,
    pub spec_id: String,
    pub period: String,
    pub scope: String,
    pub subject_id: String,
    pub used: i32,
    pub cap: i32,
    pub window_id: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Occupancy {
    pub limit_key: String,
    pub kind: String,
    pub subject_id: String,
    pub holders: Vec<CardId>,
    pub cap: i32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct RegIndex {
    pub by_bound: BTreeMap<String, Vec<RegId>>,
    pub by_aspect: BTreeMap<String, Vec<RegId>>,
    pub by_bound_aspect: BTreeMap<String, Vec<RegId>>,
    pub matching_by_aspect: BTreeMap<String, Vec<RegId>>,
    pub by_source: BTreeMap<String, Vec<RegId>>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Feasibility {
    pub focus_fp: String,
    pub answers: BTreeMap<String, LegalAnswer>,
    pub deps: BTreeMap<String, Vec<String>>,
    pub reverse: BTreeMap<String, Vec<String>>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LegalAnswer {
    pub data_ok: bool,
    pub effect_ok: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Focus {
    pub window: String,
    pub controller_id: String,
    pub open_must_ask_id: String,
    pub initiation_pool_ids: Vec<String>,
    pub response_pool_ids: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Frame {
    pub flow_id: String,
    pub env: BTreeMap<String, String>,
    pub step_index: i32,
    pub cancelled: bool,
    pub created: bool,
    pub cont_after: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ChoiceState {
    pub ask_id: String,
    pub kind: String,
    pub controller_id: String,
    pub bind_key: String,
    pub default_value: String,
    pub candidates: Vec<String>,
}

/// ST.7 内联结果源序（FAQ one-at-a-time；≠ Simultaneous）。
pub mod st7_source {
    pub const TEST_DEFAULT: u8 = 0;
    pub const INITIATOR: u8 = 1;
    pub const COMMITTED: u8 = 2;
    pub const SYMBOL: u8 = 3;
}

/// Queued ST.7 apply item metadata (collect → resolve one at a time).
///
/// Fire body (Eff / Intents) lives index-aligned on [`SkillTest::st7_bodies`] —
/// runtime only; not World_FP Data.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct St7QueuedResult {
    pub source_kind: u8,
    pub label: String,
    /// `true` = success path; `false` = fail path.
    pub on_success: bool,
}

/// One itemized modifier contributing to a skill test's skill value or difficulty.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillTestModifierEntry {
    /// Instance card ID of the source (empty if system/scenario modifier).
    #[serde(default)]
    pub source_card_id: CardId,
    /// Card definition code (e.g. `"01518"` Beat Cop, `"01516"` .45 Automatic, `"01587"` Flashlight).
    #[serde(default)]
    pub definition_id: String,
    /// Modifier category: `"constant"` | `"effect"`.
    #[serde(default)]
    pub kind: String,
    /// Signed numeric delta (e.g. `+1`, `-2`).
    pub delta: i32,
}

/// One committed card's skill icon contribution to an active skill test.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommittedCardIconsEntry {
    pub card_id: CardId,
    #[serde(default)]
    pub definition_id: String,
    pub matching_icons: i32,
    pub wild_icons: i32,
    pub total_icons: i32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SkillTest {
    pub test_id: String,
    pub investigator_id: String,
    #[serde(default)]
    pub source_card_id: CardId,
    #[serde(default)]
    pub test_kind: String,
    pub skill: String,
    pub difficulty: i32,
    #[serde(default)]
    pub base_difficulty: i32,
    #[serde(default)]
    pub difficulty_target_card_id: CardId,
    #[serde(default)]
    pub difficulty_modifiers: Vec<SkillTestModifierEntry>,
    pub committed_ids: Vec<CardId>,
    #[serde(default)]
    pub committed_icons: Vec<CommittedCardIconsEntry>,
    pub st_step: String,
    pub success: Option<bool>,
    pub fail_by: i32,
    /// Investigator's printed skill value before any constant/effect modifiers.
    #[serde(default)]
    pub printed_base_skill: i32,
    /// Skill before untyped `skill_value` fold (typed folds belong in this base).
    pub base_skill: i32,
    /// Itemized active constant & effect skill modifiers applying to this test.
    #[serde(default)]
    pub skill_modifiers: Vec<SkillTestModifierEntry>,
    /// Exact sum of `skill_modifiers` deltas.
    #[serde(default)]
    pub skill_modifier_total: i32,
    /// After ST.5 FoldStat `skill_value` (+ chaos_modifier), or live pre-chaos total during ST.1–ST.2.
    pub modified_skill: i32,
    /// Sum of ST.4 symbol modifiers this test.
    pub chaos_modifier: i32,
    /// Auto-fail from ST.4 (autofail token / table).
    pub auto_fail: bool,
    /// Index into `data.chaos_bag.revealed` for the latest ST.3 batch.
    pub reveal_batch_start: usize,
    /// Player Window focus on this test (≠ Framework cursor; OQ-04-01).
    pub waiting_player_window: bool,
    pub pending_player_window: String,
    /// ST.7 results collected before apply (FAQ inline order).
    pub st7_queue: Vec<St7QueuedResult>,
    /// Index-aligned ST.7 fire bodies (Eff / Intents). Runtime; not Data.
    #[serde(skip)]
    pub st7_bodies: Vec<crate::skill_test::St7FireBody>,
    /// Labels applied one-at-a-time during ST.7 (audit / tests).
    pub st7_apply_log: Vec<String>,
}

impl Snapshot {
    pub fn region_for_place(&self, host_card_id: &str, place: &str) -> Option<&Region> {
        self.data
            .board
            .regions
            .values()
            .find(|r| r.host_card_id == host_card_id && r.place == place)
    }

    pub fn region_id_for_place(&self, host_card_id: &str, place: &str) -> Option<&RegionId> {
        self.data.board.regions.iter().find_map(|(id, r)| {
            if r.host_card_id == host_card_id && r.place == place {
                Some(id)
            } else {
                None
            }
        })
    }

    pub fn region_for_player_place(&self, host_player_id: &str, place: &str) -> Option<&Region> {
        self.data
            .board
            .regions
            .values()
            .find(|r| r.host_player_id == host_player_id && r.place == place)
    }

    /// Token count on a card's `tokens` place (0 if missing).
    pub fn token_on_card(&self, card_id: &str, token_type: &str) -> i32 {
        self.region_for_place(card_id, "tokens")
            .and_then(|r| r.token_stacks.get(token_type).copied())
            .unwrap_or(0)
    }

    pub fn resources_of(&self, player_id: &str) -> i32 {
        self.region_for_player_place(player_id, "resource_pool")
            .and_then(|r| r.token_stacks.get("resource").copied())
            .unwrap_or(0)
    }

    pub fn location_of(&self, card_id: &str) -> Option<&CardId> {
        for (loc_id, card) in &self.data.board.cards {
            if card.card_type != CardType::Location {
                continue;
            }
            let Some(region) = self.region_for_place(loc_id, "on") else {
                continue;
            };
            if region.card_ids.iter().any(|id| id == card_id) {
                return Some(loc_id);
            }
        }
        None
    }

    pub fn is_engaged_with(&self, enemy_id: &str, investigator_id: &str) -> bool {
        self.data.facts.relations.values().any(|r| match &r.body {
            RelationBody::Engagement {
                enemy_id: e,
                investigator_id: i,
            } => e == enemy_id && i == investigator_id,
            RelationBody::HiddenAsIfBearer { .. } => false,
        })
    }

    /// FaceAudience permission query (not a settlement leaf).
    ///
    /// - [`Audience::All`] → any observer
    /// - [`Audience::Controller`] → observer == card.controller_id
    /// - [`Audience::HiddenAll`] / missing → nobody
    pub fn face_known_to(&self, card_id: &str, observer_id: &str) -> bool {
        match self.data.audience.get(card_id) {
            Some(Audience::All) => true,
            Some(Audience::Controller) => self
                .data
                .board
                .cards
                .get(card_id)
                .is_some_and(|c| c.controller_id == observer_id),
            Some(Audience::HiddenAll) | None => false,
        }
    }

    /// Bearer-scoped eligibility: abilities **on** a Hidden card may affect /
    /// be legal for `bearer_id` (constant active + trigger feasibility).
    ///
    /// Reads [`RelationBody::HiddenAsIfBearer`] — **not** threat_area Placement.
    pub fn hidden_ability_legal_for_bearer(&self, card_id: &str, bearer_id: &str) -> bool {
        self.data.facts.relations.values().any(|r| match &r.body {
            RelationBody::HiddenAsIfBearer {
                card_id: c,
                bearer_id: b,
            } => c == card_id && b == bearer_id,
            _ => false,
        })
    }
}

#[cfg(test)]
mod shape_tests {
    use super::*;

    #[test]
    fn data_partitions_exist_board_is_cards_regions_only() {
        let snap = Snapshot::default();
        let v = serde_json::to_value(&snap.data).unwrap();
        let obj = v.as_object().unwrap();
        for key in [
            "board",
            "facts",
            "constraints",
            "limits",
            "framework",
            "chaos_bag",
            "symbol_table",
            "seats",
            "audience",
            "next_id",
        ] {
            assert!(obj.contains_key(key), "missing data.{key}");
        }
        let board = obj["board"].as_object().unwrap();
        assert_eq!(board.len(), 2);
        assert!(board.contains_key("cards"));
        assert!(board.contains_key("regions"));
        assert!(!board.contains_key("limits"));
        assert!(!board.contains_key("framework"));
        assert!(!board.contains_key("seats"));
    }

    #[test]
    fn guard_intent_carries_both_polarities() {
        let restrict = PolicyBody::GuardIntent {
            polarity: GuardPolarity::Restrict,
            gate: GatePayload::Play {
                scope: GateScope::Subject {
                    subject_id: "I".into(),
                },
            },
        };
        let permit = PolicyBody::GuardIntent {
            polarity: GuardPolarity::Permit,
            gate: GatePayload::Play {
                scope: GateScope::Subject {
                    subject_id: "I".into(),
                },
            },
        };
        assert_eq!(restrict.kind(), PolicyKind::GuardIntent);
        assert_eq!(permit.kind(), PolicyKind::GuardIntent);
        match (&restrict, &permit) {
            (
                PolicyBody::GuardIntent {
                    polarity: GuardPolarity::Restrict,
                    ..
                },
                PolicyBody::GuardIntent {
                    polarity: GuardPolarity::Permit,
                    ..
                },
            ) => {}
            _ => panic!("expected Restrict and Permit ends"),
        }
    }
}
