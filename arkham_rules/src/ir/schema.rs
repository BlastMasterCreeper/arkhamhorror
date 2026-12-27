//! Typed FP IR AST schema and corpus loader (`docs/fp-*-ir.json`).
//!
//! Mirrors the canonical JSON emitted by `tools/fp_ir_compile.py`:
//! - 5 compiled corpora (`fp-framework-rules-ir.json`, `fp-keyword-ir.json`,
//!   `fp-instruction-ir.json`, `fp-cards-ir.json`, `fp-campaign-notz-ir.json`)
//! - 20 closed statement variants (`IrStmt`)
//! - Typed hooks (`IrHook`) and limits (`IrLimit`) with open expression/register JSON values
//!   evaluated by [`crate::ir::eval`].

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Canonical compiled IR filenames under `docs/`.
pub const CANONICAL_IR_FILES: &[&str] = &[
    "fp-framework-rules-ir.json",
    "fp-keyword-ir.json",
    "fp-instruction-ir.json",
    "fp-cards-ir.json",
    "fp-campaign-notz-ir.json",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IrLoadError {
    Io { path: String, message: String },
    Json { source: String, message: String },
}

impl std::fmt::Display for IrLoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io { path, message } => write!(f, "io error reading {path}: {message}"),
            Self::Json { source, message } => write!(f, "json parse error in {source}: {message}"),
        }
    }
}

/// Top-level compiled ability entry in `docs/fp-*-ir.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IrAbility {
    pub ability_id: String,
    pub ability_kind: String,
    #[serde(default)]
    pub card_code: Option<String>,
    #[serde(default)]
    pub campaign_id: Option<String>,
    #[serde(default)]
    pub scenario_id: Option<String>,
    #[serde(default)]
    pub play_form: Option<String>,
    #[serde(default)]
    pub action_type: Option<String>,
    #[serde(default)]
    pub active_zone: Option<String>,
    #[serde(default)]
    pub hook: Option<IrHook>,
    #[serde(default = "default_always_expr")]
    pub condition: Value,
    #[serde(default)]
    pub limit: IrLimit,
    #[serde(default)]
    pub costs: Vec<IrStmt>,
    #[serde(default)]
    pub effects: Vec<IrStmt>,
}

fn default_always_expr() -> Value {
    serde_json::json!({ "always": null })
}

/// Timing / window subscription attached to an ability.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IrHook {
    #[serde(default)]
    pub flow_id: Option<String>,
    #[serde(default)]
    pub flow_ids: Vec<String>,
    #[serde(default)]
    pub primitive: Option<String>,
    #[serde(default)]
    pub window: Option<String>,
    #[serde(default)]
    pub step: Option<String>,
    pub slot: String,
    #[serde(default)]
    pub timing_word: Option<String>,
}

impl IrHook {
    /// Returns true if this hook matches `(flow_id, step, slot)`.
    pub fn matches_flow(&self, flow_id: &str, step: Option<&str>, slot: &str) -> bool {
        if self.slot != slot {
            return false;
        }
        let flow_match = self.flow_id.as_deref() == Some(flow_id)
            || self.flow_ids.iter().any(|id| id == flow_id);
        if !flow_match {
            return false;
        }
        match (&self.step, step) {
            (None, None) => true,
            (Some(h), Some(s)) => h == s,
            _ => false,
        }
    }

    pub fn matches_primitive(&self, primitive: &str, slot: &str) -> bool {
        self.slot == slot && self.primitive.as_deref() == Some(primitive)
    }

    pub fn subscribed_flows(&self) -> Vec<&str> {
        let mut out = Vec::new();
        if let Some(id) = self.flow_id.as_deref() {
            out.push(id);
        }
        for id in &self.flow_ids {
            out.push(id.as_str());
        }
        out
    }
}

/// Usage frequency cap (`limit` field).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum IrLimit {
    /// `"unlimited"` (or string shorthand)
    Tag(String),
    OncePer {
        once_per: String,
    },
    GroupOncePer {
        group_once_per: String,
    },
    CountPer {
        n: u32,
        per: String,
    },
}

impl Default for IrLimit {
    fn default() -> Self {
        Self::Tag("unlimited".into())
    }
}

impl IrLimit {
    pub fn max_uses_and_period(&self) -> Option<(u32, &str, bool)> {
        match self {
            Self::Tag(s) if s == "unlimited" => None,
            Self::Tag(other) => Some((1, other.as_str(), false)),
            Self::OncePer { once_per } => Some((1, once_per.as_str(), false)),
            Self::GroupOncePer { group_once_per } => Some((1, group_once_per.as_str(), true)),
            Self::CountPer { n, per } => Some((*n, per.as_str(), false)),
        }
    }
}

/// All 20 closed statement forms emitted by `tools/fp_ir_compile.py`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IrStmt {
    Flow(FlowStmt),
    Register(Value),
    Unregister(Value),
    If(IfStmt),
    Select(SelectStmt),
    Query(QueryStmt),
    MoveCard(MoveCardStmt),
    TransferMarker(TransferMarkerStmt),
    Seq(Vec<IrStmt>),
    Repeat(RepeatStmt),
    Then(ThenStmt),
    And(AndStmt),
    Group(Vec<IrStmt>),
    ChronicleLog(ChronicleLogStmt),
    ChronicleRemember(ChronicleRememberStmt),
    SetFace(SetFaceStmt),
    Pass(Option<Value>),
    Empty(Option<Value>),
    ConsumeLimit(Option<Value>),
    PayCosts(Option<Value>),
    ResolveEffects(Option<Value>),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FlowInsert {
    pub at: String,
    #[serde(default)]
    pub body: Vec<IrStmt>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FlowStmt {
    pub flow_id: String,
    #[serde(default)]
    pub env: BTreeMap<String, Value>,
    #[serde(default)]
    pub inserts: Vec<FlowInsert>,
    #[serde(default)]
    pub body: Vec<IrStmt>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IfStmt {
    pub pred: Value,
    pub then: Box<IrStmt>,
    #[serde(rename = "else", default)]
    pub else_branch: Option<Box<IrStmt>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SelectQuantity {
    #[serde(default)]
    pub exact: Option<Value>,
    #[serde(default)]
    pub min: Option<Value>,
    #[serde(default)]
    pub max: Option<Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SelectStmt {
    pub bind_key: String,
    #[serde(default)]
    pub from: Option<Value>,
    #[serde(default)]
    pub options: Option<Vec<String>>,
    #[serde(default)]
    pub quantity: Option<SelectQuantity>,
    #[serde(default)]
    pub optional: bool,
    /// `"assign"` for `AssignAmounts`, absent for `PickEntities` / `PickOption`.
    #[serde(default)]
    pub mode: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct QueryStmt {
    pub bind_key: String,
    pub val: Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MoveCardStmt {
    pub card: Value,
    pub to: Value,
    #[serde(default)]
    pub index: Option<Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TransferMarkerStmt {
    pub kind: Value,
    pub amount: Value,
    pub from: Value,
    pub to: Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RepeatStmt {
    #[serde(default)]
    pub over: Option<Value>,
    #[serde(default)]
    pub bind_key: Option<String>,
    #[serde(default)]
    pub order: Option<String>,
    #[serde(default)]
    pub times: Option<Value>,
    #[serde(default)]
    pub until: Option<Value>,
    #[serde(default)]
    pub body: Vec<IrStmt>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ThenStmt {
    pub before: Box<IrStmt>,
    pub then: Box<IrStmt>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AndStmt {
    pub left: Box<IrStmt>,
    pub right: Box<IrStmt>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChronicleLogStmt {
    pub text: Value,
    #[serde(default)]
    pub section: Option<String>,
    #[serde(default)]
    pub action: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChronicleRememberStmt {
    pub key: String,
    pub value: Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SetFaceStmt {
    pub card: Value,
    pub face: Value,
}

/// Indexed repository of compiled FP IR abilities.
#[derive(Clone, Debug, Default)]
pub struct IrCorpus {
    abilities: Vec<IrAbility>,
    by_id: BTreeMap<String, usize>,
    by_card_code: BTreeMap<String, Vec<usize>>,
    by_hook_flow: BTreeMap<String, Vec<usize>>,
    by_primitive: BTreeMap<String, Vec<usize>>,
}

impl IrCorpus {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.abilities.len()
    }

    pub fn is_empty(&self) -> bool {
        self.abilities.is_empty()
    }

    pub fn abilities(&self) -> &[IrAbility] {
        &self.abilities
    }

    pub fn get(&self, ability_id: &str) -> Option<&IrAbility> {
        self.by_id.get(ability_id).map(|&idx| &self.abilities[idx])
    }

    pub fn for_card(&self, card_code: &str) -> Vec<&IrAbility> {
        self.by_card_code
            .get(card_code)
            .map(|idxs| idxs.iter().map(|&i| &self.abilities[i]).collect())
            .unwrap_or_default()
    }

    /// Return all abilities subscribing to `(flow_id, step, slot)`.
    pub fn matching_flow_hooks(
        &self,
        flow_id: &str,
        step: Option<&str>,
        slot: &str,
    ) -> Vec<&IrAbility> {
        let Some(idxs) = self.by_hook_flow.get(flow_id) else {
            return Vec::new();
        };
        idxs.iter()
            .map(|&i| &self.abilities[i])
            .filter(|a| {
                a.hook
                    .as_ref()
                    .is_some_and(|h| h.matches_flow(flow_id, step, slot))
            })
            .collect()
    }

    /// Return all abilities subscribing to `(primitive, slot)` (e.g. `move_card` + `after`).
    pub fn matching_primitive_hooks(&self, primitive: &str, slot: &str) -> Vec<&IrAbility> {
        let Some(idxs) = self.by_primitive.get(primitive) else {
            return Vec::new();
        };
        idxs.iter()
            .map(|&i| &self.abilities[i])
            .filter(|a| {
                a.hook
                    .as_ref()
                    .is_some_and(|h| h.matches_primitive(primitive, slot))
            })
            .collect()
    }

    /// Insert one ability, replacing any existing entry with the same `ability_id`.
    pub fn push(&mut self, ability: IrAbility) {
        if let Some(&existing_idx) = self.by_id.get(&ability.ability_id) {
            self.abilities[existing_idx] = ability;
            self.rebuild_indexes();
            return;
        }
        let idx = self.abilities.len();
        self.index_one(idx, &ability);
        self.abilities.push(ability);
    }

    /// Parse and append an array of abilities from a compiled `fp-*-ir.json` string.
    pub fn load_json_str(&mut self, json: &str, source_label: &str) -> Result<usize, IrLoadError> {
        let parsed: Vec<IrAbility> =
            serde_json::from_str(json).map_err(|e| IrLoadError::Json {
                source: source_label.into(),
                message: e.to_string(),
            })?;
        let count = parsed.len();
        for ab in parsed {
            self.push(ab);
        }
        Ok(count)
    }

    /// Load all 5 canonical `docs/fp-*-ir.json` corpora from `docs_dir`.
    pub fn load_canonical_dir(&mut self, docs_dir: &Path) -> Result<usize, IrLoadError> {
        let mut total = 0;
        for name in CANONICAL_IR_FILES {
            let path = docs_dir.join(name);
            let content = std::fs::read_to_string(&path).map_err(|e| IrLoadError::Io {
                path: path.display().to_string(),
                message: e.to_string(),
            })?;
            total += self.load_json_str(&content, name)?;
        }
        Ok(total)
    }

    fn index_one(&mut self, idx: usize, ability: &IrAbility) {
        self.by_id.insert(ability.ability_id.clone(), idx);
        if let Some(code) = &ability.card_code {
            self.by_card_code.entry(code.clone()).or_default().push(idx);
        }
        if let Some(hook) = &ability.hook {
            for fid in hook.subscribed_flows() {
                self.by_hook_flow
                    .entry(fid.to_string())
                    .or_default()
                    .push(idx);
            }
            if let Some(prim) = &hook.primitive {
                self.by_primitive.entry(prim.clone()).or_default().push(idx);
            }
        }
    }

    fn rebuild_indexes(&mut self) {
        self.by_id.clear();
        self.by_card_code.clear();
        self.by_hook_flow.clear();
        self.by_primitive.clear();
        let snapshot = self.abilities.clone();
        for (idx, ab) in snapshot.iter().enumerate() {
            self.index_one(idx, ab);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn repo_docs_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("docs")
    }

    #[test]
    fn parses_all_five_compiled_ir_corpora_losslessly() {
        let mut corpus = IrCorpus::new();
        let loaded = corpus.load_canonical_dir(&repo_docs_dir()).unwrap();
        assert_eq!(loaded, 426);
        assert_eq!(corpus.len(), 426);

        // Spot-check campaign, framework, keyword, and Gathering card lookups
        assert!(corpus.get("night_of_the_zealot:setup:0").is_some());
        assert!(corpus.get("the_gathering:setup:0").is_some());
        assert!(corpus.get("the_gathering:resolution:0").is_some());
        assert!(corpus.get("framework:setup_01").is_some());
        assert!(corpus.get("01105:forced:0").is_some());
        assert!(corpus.get("01108:forced:0").is_some());
        assert!(corpus.get("01110:forced:0").is_some());
        assert!(corpus.get("01501:reaction:0").is_some());

        // Hook index lookup
        let camp_hooks = corpus.matching_flow_hooks("seq.campaign", Some("campaign_setup"), "after");
        assert!(camp_hooks
            .iter()
            .any(|a| a.ability_id == "night_of_the_zealot:setup:0"));

        let move_hooks = corpus.matching_flow_hooks("seq.effect.move", None, "after");
        assert!(move_hooks.iter().any(|a| a.ability_id == "01113:forced:0"));
    }
}
