//! Pure FP IR expression & set-algebra evaluator over [`Snapshot`] + [`DefinitionTable`].
//!
//! Evaluates every expression, projection, characteristic, chronicle query, and
//! set-algebra node emitted by `tools/fp_ir_compile.py` without mutating world state.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::characteristic::{
    effective_keywords, effective_traits, is_weakness, victory_points, DefinitionTable,
};
use crate::ir::schema::IrCorpus;
use crate::world::{CardType, Face, PolicyBody, Snapshot};

/// Runtime value produced by FP IR expressions and bound in `IrEnv`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum IrVal {
    Null,
    Bool(bool),
    Int(i64),
    Str(String),
    List(Vec<IrVal>),
    Map(BTreeMap<String, i64>),
}

impl Default for IrVal {
    fn default() -> Self {
        Self::Null
    }
}

impl IrVal {
    pub fn from_json(v: &Value) -> Self {
        match v {
            Value::Null => Self::Null,
            Value::Bool(b) => Self::Bool(*b),
            Value::Number(n) => Self::Int(n.as_i64().unwrap_or(0)),
            Value::String(s) => Self::Str(s.clone()),
            Value::Array(arr) => Self::List(arr.iter().map(Self::from_json).collect()),
            Value::Object(obj) => {
                let mut m = BTreeMap::new();
                for (k, val) in obj {
                    if let Some(n) = val.as_i64() {
                        m.insert(k.clone(), n);
                    }
                }
                Self::Map(m)
            }
        }
    }

    pub fn as_bool(&self) -> bool {
        match self {
            Self::Null => false,
            Self::Bool(b) => *b,
            Self::Int(n) => *n != 0,
            Self::Str(s) => !s.is_empty() && s != "false",
            Self::List(l) => !l.is_empty(),
            Self::Map(m) => !m.is_empty(),
        }
    }

    pub fn as_i64(&self) -> i64 {
        match self {
            Self::Int(n) => *n,
            Self::Bool(b) => i64::from(*b),
            Self::Str(s) => s.parse::<i64>().unwrap_or(0),
            Self::List(l) => {
                if l.len() == 1 {
                    l[0].as_i64()
                } else {
                    l.len() as i64
                }
            }
            Self::Map(m) => m.values().sum(),
            Self::Null => 0,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(s) => Some(s.as_str()),
            Self::List(l) if l.len() == 1 => l[0].as_str(),
            _ => None,
        }
    }

    pub fn as_id_list(&self) -> Vec<String> {
        match self {
            Self::Null => Vec::new(),
            Self::Str(s) => {
                if s.is_empty() {
                    Vec::new()
                } else {
                    vec![s.clone()]
                }
            }
            Self::List(l) => l
                .iter()
                .flat_map(|item| item.as_id_list())
                .collect(),
            Self::Map(m) => m
                .iter()
                .filter(|(_, &v)| v > 0)
                .map(|(k, _)| k.clone())
                .collect(),
            Self::Int(n) => vec![n.to_string()],
            Self::Bool(b) => vec![b.to_string()],
        }
    }

    pub fn to_memory_string(&self) -> String {
        match self {
            Self::Null => String::new(),
            Self::Bool(b) => b.to_string(),
            Self::Int(n) => n.to_string(),
            Self::Str(s) => s.clone(),
            Self::List(l) => l
                .iter()
                .map(Self::to_memory_string)
                .collect::<Vec<_>>()
                .join(","),
            Self::Map(m) => serde_json::to_string(m).unwrap_or_else(|_| "{}".into()),
        }
    }
}

/// FP IR equality: treats singleton list `[x]` as equal to scalar `x` (because `each_in`
/// always returns a set while `ref` / `step` hold scalar entity ids), and treats `Null` as `"none"`.
pub fn ir_eq(a: &IrVal, b: &IrVal) -> bool {
    match (a, b) {
        (IrVal::Null, IrVal::Str(s)) | (IrVal::Str(s), IrVal::Null) if s == "none" => true,
        (IrVal::List(l), other) if l.len() == 1 && !matches!(other, IrVal::List(_)) => {
            ir_eq(&l[0], other)
        }
        (other, IrVal::List(l)) if l.len() == 1 && !matches!(other, IrVal::List(_)) => {
            ir_eq(other, &l[0])
        }
        (IrVal::Int(x), IrVal::Str(s)) | (IrVal::Str(s), IrVal::Int(x)) => {
            s.parse::<i64>().ok() == Some(*x)
        }
        (IrVal::Bool(x), IrVal::Str(s)) | (IrVal::Str(s), IrVal::Bool(x)) => {
            (*x && s == "true") || (!*x && s == "false")
        }
        _ => a == b,
    }
}

/// Snapshot-aware equality: additionally treats a region id (e.g. `"transit_inv_roland"`) as
/// equal to its zone place string (e.g. `"transit"`), so `eq(step.destination, "transit")`
/// and `proj(step.destination, "host")` both work on the same region id value.
pub fn ir_eq_in_snap(snap: &Snapshot, a: &IrVal, b: &IrVal) -> bool {
    if ir_eq(a, b) {
        return true;
    }
    let check_region_zone = |rval: &IrVal, zval: &IrVal| -> bool {
        let (Some(rid), Some(z)) = (rval.as_str(), zval.as_str()) else {
            return false;
        };
        if let Some(reg) = snap.data.board.regions.get(rid) {
            return zone_matches(&reg.place, z);
        }
        false
    };
    check_region_zone(a, b) || check_region_zone(b, a)
}

/// Execution environment for evaluating an IR ability or flow frame.
#[derive(Clone, Debug, Default)]
pub struct IrEnv {
    pub source_card_id: String,
    pub controller_id: String,
    pub triggerer_id: String,
    pub performing_id: String,
    pub causing_flow: String,
    pub active_ability_id: String,
    pub step_env: BTreeMap<String, IrVal>,
    pub flow_envs: Vec<(String, BTreeMap<String, IrVal>)>,
    pub memory: BTreeMap<String, IrVal>,
    pub locals: BTreeMap<String, IrVal>,
}

impl IrEnv {
    pub fn resolve_ref(&self, snap: &Snapshot, name: &str) -> IrVal {
        match name {
            "source" => IrVal::Str(self.source_card_id.clone()),
            "controller" => {
                if !self.controller_id.is_empty() {
                    IrVal::Str(self.controller_id.clone())
                } else if let Some(c) = snap.data.board.cards.get(&self.source_card_id) {
                    IrVal::Str(c.controller_id.clone())
                } else {
                    IrVal::Str(snap.data.framework.active_investigator_id.clone())
                }
            }
            "triggerer" => {
                if !self.triggerer_id.is_empty() {
                    IrVal::Str(self.triggerer_id.clone())
                } else if !self.performing_id.is_empty() {
                    IrVal::Str(self.performing_id.clone())
                } else if !self.controller_id.is_empty() {
                    IrVal::Str(self.controller_id.clone())
                } else {
                    IrVal::Str(snap.data.framework.active_investigator_id.clone())
                }
            }
            "performing" => {
                if !self.performing_id.is_empty() {
                    IrVal::Str(self.performing_id.clone())
                } else if let Some(st) = snap.run.skill_tests.last() {
                    IrVal::Str(st.investigator_id.clone())
                } else if !self.controller_id.is_empty() {
                    IrVal::Str(self.controller_id.clone())
                } else {
                    IrVal::Str(snap.data.framework.active_investigator_id.clone())
                }
            }
            "active_investigator" => {
                if !snap.data.framework.active_investigator_id.is_empty() {
                    IrVal::Str(snap.data.framework.active_investigator_id.clone())
                } else if !self.controller_id.is_empty() {
                    IrVal::Str(self.controller_id.clone())
                } else {
                    IrVal::Str(snap.data.framework.lead_investigator_id.clone())
                }
            }
            "lead_investigator" => {
                if !snap.data.framework.lead_investigator_id.is_empty() {
                    IrVal::Str(snap.data.framework.lead_investigator_id.clone())
                } else if let Some(first_inv) = snap.data.seats.keys().next() {
                    IrVal::Str(first_inv.clone())
                } else {
                    IrVal::Null
                }
            }
            "current_act" => IrVal::Str(snap.data.framework.current_act_id.clone()),
            "current_agenda" => IrVal::Str(snap.data.framework.current_agenda_id.clone()),
            _ => IrVal::Str(name.to_string()),
        }
    }

    /// Evaluate a JSON value in statement/env position where bare strings matching ref keywords
    /// (e.g. `"controller"`, `"source"`, `"lead_investigator"`) resolve to their entity ids.
    pub fn resolve_arg(&self, snap: &Snapshot, defs: &DefinitionTable, raw: &Value) -> IrVal {
        self.resolve_arg_with_corpus(snap, defs, None, raw)
    }

    pub fn resolve_arg_with_corpus(
        &self,
        snap: &Snapshot,
        defs: &DefinitionTable,
        corpus: Option<&IrCorpus>,
        raw: &Value,
    ) -> IrVal {
        if let Value::String(s) = raw {
            match s.as_str() {
                "source"
                | "controller"
                | "triggerer"
                | "performing"
                | "active_investigator"
                | "lead_investigator"
                | "current_act"
                | "current_agenda" => return self.resolve_ref(snap, s),
                "investigators_in_game" | "campaign_investigator_cards" => {
                    return eval_named_set(snap, s);
                }
                _ => return IrVal::Str(s.clone()),
            }
        }
        eval_expr_with_corpus(snap, defs, corpus, self, raw)
    }
}

/// Resolve the location id of an entity (`card_id` itself if it is a Location, else `snap.location_of`,
/// following `play_area` / `threat_area` cards to their host investigator's location).
pub fn resolve_location_of(snap: &Snapshot, entity_id: &str) -> Option<String> {
    if let Some(c) = snap.data.board.cards.get(entity_id) {
        if c.card_type == CardType::Location {
            return Some(entity_id.to_string());
        }
    }
    if let Some(loc) = snap.location_of(entity_id) {
        return Some(loc.clone());
    }
    // Check regions with place == "at" | "location" | "on", or attached to a host investigator (`play_area` / `threat_area`)
    for reg in snap.data.board.regions.values() {
        if !reg.card_ids.iter().any(|cid| cid == entity_id) || reg.host_card_id.is_empty() {
            continue;
        }
        if matches!(reg.place.as_str(), "on" | "at" | "location") {
            return Some(reg.host_card_id.clone());
        }
        if matches!(reg.place.as_str(), "play_area" | "play" | "threat_area")
            && reg.host_card_id != entity_id
        {
            return resolve_location_of(snap, &reg.host_card_id);
        }
    }
    None
}

/// Find the zone/place name containing `card_id`.
pub fn card_zone_of<'a>(snap: &'a Snapshot, card_id: &str) -> Option<&'a str> {
    snap.data.board.regions.values().find_map(|r| {
        if r.card_ids.iter().any(|cid| cid == card_id) {
            Some(r.place.as_str())
        } else {
            None
        }
    })
}

/// Normalize zone alias matching (`play` matches `play` / `play_area` / `on` / `threat_area`, etc.).
pub fn zone_matches(region_place: &str, query_zone: &str) -> bool {
    if region_place == query_zone {
        return true;
    }
    match query_zone {
        "play" => matches!(
            region_place,
            "play" | "play_area" | "on" | "at" | "location" | "threat_area" | "locations"
        ),
        "play_area" => matches!(region_place, "play_area" | "play"),
        "investigator_deck" => matches!(region_place, "investigator_deck" | "deck"),
        "investigator_discard" => matches!(region_place, "investigator_discard" | "discard"),
        "in_play" => matches!(
            region_place,
            "play" | "play_area" | "on" | "at" | "location" | "threat_area" | "locations"
        ),
        _ => false,
    }
}

pub fn zone_class_of(zone: &str) -> &'static str {
    match zone {
        "play" | "play_area" | "on" | "at" | "location" | "threat_area" | "locations" => "in_play",
        "hand" | "investigator_deck" | "deck" | "investigator_discard" | "discard"
        | "encounter_deck" | "encounter_discard" | "set_aside" | "removed_from_game"
        | "victory_display" | "collection" | "limbo" | "transit" => "out_of_play",
        _ => "out_of_play",
    }
}

/// Shortest BFS distance over printed + dynamic `connect_locations` between two locations.
pub fn shortest_location_distance(snap: &Snapshot, from: &str, to: &str) -> Option<i64> {
    shortest_location_distance_with_corpus(snap, None, None, from, to)
}

pub fn shortest_location_distance_with_corpus(
    snap: &Snapshot,
    defs: Option<&DefinitionTable>,
    corpus: Option<&IrCorpus>,
    from: &str,
    to: &str,
) -> Option<i64> {
    if from == to {
        return Some(0);
    }
    let mut visited = BTreeSet::new();
    let mut queue = VecDeque::new();
    visited.insert(from.to_string());
    queue.push_back((from.to_string(), 0i64));
    while let Some((cur, dist)) = queue.pop_front() {
        let conns: Vec<String> = match (defs, corpus) {
            (Some(d), Some(c)) => {
                crate::ir::constants::effective_location_connections(snap, d, c, &cur)
            }
            _ => snap
                .data
                .board
                .cards
                .get(&cur)
                .map(|c| c.connections.clone())
                .unwrap_or_default(),
        };
        for nxt in conns {
            if nxt == to {
                return Some(dist + 1);
            }
            if visited.insert(nxt.clone()) {
                queue.push_back((nxt, dist + 1));
            }
        }
    }
    None
}

/// Evaluate any FP IR expression or set expression into an [`IrVal`].
pub fn eval_expr(
    snap: &Snapshot,
    defs: &DefinitionTable,
    env: &IrEnv,
    expr: &Value,
) -> IrVal {
    eval_expr_with_corpus(snap, defs, None, env, expr)
}

/// Evaluate any FP IR expression with access to the compiled [`IrCorpus`] (needed for
/// `proj(..., "has_revelation")` / `proj(..., "has_objective")` etc.).
pub fn eval_expr_with_corpus(
    snap: &Snapshot,
    defs: &DefinitionTable,
    corpus: Option<&IrCorpus>,
    env: &IrEnv,
    expr: &Value,
) -> IrVal {
    match expr {
        Value::Null => IrVal::Null,
        Value::Bool(b) => IrVal::Bool(*b),
        Value::Number(n) => IrVal::Int(n.as_i64().unwrap_or(0)),
        Value::String(s) => match s.as_str() {
            "investigators_in_game"
            | "campaign_investigator_cards"
            | "encounter_deck"
            | "encounter_discard"
            | "doom_in_play"
            | "collection"
            | "victory_display" => eval_named_set(snap, s),
            _ => IrVal::Str(s.clone()),
        },
        Value::Array(arr) => IrVal::List(
            arr.iter()
                .map(|x| eval_expr_with_corpus(snap, defs, corpus, env, x))
                .collect(),
        ),
        Value::Object(map) => {
            if map.len() != 1 {
                return IrVal::from_json(expr);
            }
            let (op, arg) = map.iter().next().unwrap();
            match op.as_str() {
                "always" => IrVal::Bool(true),
                "lit" => IrVal::from_json(arg),
                "ref" => match arg.as_str() {
                    Some(name) => env.resolve_ref(snap, name),
                    None => IrVal::Null,
                },
                "step" => match arg.as_str() {
                    Some("causing_flow") => env
                        .step_env
                        .get("causing_flow")
                        .cloned()
                        .unwrap_or_else(|| {
                            if env.causing_flow.is_empty() {
                                IrVal::Null
                            } else {
                                IrVal::Str(env.causing_flow.clone())
                            }
                        }),
                    Some(key) => env.step_env.get(key).cloned().unwrap_or(IrVal::Null),
                    None => IrVal::Null,
                },
                "causing" => {
                    let land_fid = arg
                        .get("land")
                        .and_then(|l| l.get("flow_id"))
                        .and_then(Value::as_str);
                    let key = arg.get("step").and_then(Value::as_str).unwrap_or("");
                    if key.is_empty() {
                        IrVal::Null
                    } else {
                        env.flow_envs
                            .iter()
                            .rev()
                            .find(|(fid, _)| land_fid.is_none_or(|lf| fid == lf))
                            .and_then(|(_, m)| m.get(key).cloned())
                            .or_else(|| {
                                if key == "subject" {
                                    env.step_env.get("enemy").cloned()
                                } else {
                                    env.step_env.get(key).cloned()
                                }
                            })
                            .unwrap_or(IrVal::Null)
                    }
                }
                "memory" => {
                    let key = arg
                        .get("key")
                        .and_then(Value::as_str)
                        .or_else(|| arg.as_str())
                        .unwrap_or("");
                    if let Some(val) = env.memory.get(key) {
                        val.clone()
                    } else if let Some(s) = snap
                        .run
                        .memory
                        .get("ir")
                        .and_then(|m| m.get(key))
                        .or_else(|| snap.run.memory.get("interaction").and_then(|m| m.get(key)))
                    {
                        IrVal::Str(s.clone())
                    } else {
                        IrVal::Null
                    }
                }
                "var" => match arg.as_str() {
                    Some(name) => env.locals.get(name).cloned().unwrap_or(IrVal::Null),
                    None => IrVal::Null,
                },
                "eq" => {
                    let Some(arr) = arg.as_array() else {
                        return IrVal::Bool(false);
                    };
                    if arr.len() < 2 {
                        return IrVal::Bool(false);
                    }
                    let a = eval_expr_with_corpus(snap, defs, corpus, env, &arr[0]);
                    let b = eval_expr_with_corpus(snap, defs, corpus, env, &arr[1]);
                    IrVal::Bool(ir_eq_in_snap(snap, &a, &b))
                }
                "cmp" => {
                    let left = arg
                        .get("left")
                        .map(|v| eval_expr_with_corpus(snap, defs, corpus, env, v).as_i64())
                        .unwrap_or(0);
                    let right = arg
                        .get("right")
                        .map(|v| eval_expr_with_corpus(snap, defs, corpus, env, v).as_i64())
                        .unwrap_or(0);
                    let res = match arg.get("op").and_then(Value::as_str).unwrap_or("eq") {
                        "eq" => left == right,
                        "ne" => left != right,
                        "lt" => left < right,
                        "le" => left <= right,
                        "gt" => left > right,
                        "ge" => left >= right,
                        _ => false,
                    };
                    IrVal::Bool(res)
                }
                "all" => {
                    let ok = arg.as_array().map_or(true, |arr| {
                        arr.iter()
                            .all(|x| eval_expr_with_corpus(snap, defs, corpus, env, x).as_bool())
                    });
                    IrVal::Bool(ok)
                }
                "any" => {
                    let ok = arg.as_array().map_or(false, |arr| {
                        arr.iter()
                            .any(|x| eval_expr_with_corpus(snap, defs, corpus, env, x).as_bool())
                    });
                    IrVal::Bool(ok)
                }
                "not" => IrVal::Bool(!eval_expr_with_corpus(snap, defs, corpus, env, arg).as_bool()),
                "includes" => {
                    let Some(arr) = arg.as_array() else {
                        return IrVal::Bool(false);
                    };
                    if arr.len() < 2 {
                        return IrVal::Bool(false);
                    }
                    let container = eval_expr_with_corpus(snap, defs, corpus, env, &arr[0]);
                    let elem = eval_expr_with_corpus(snap, defs, corpus, env, &arr[1]);
                    let needle = elem.as_str().unwrap_or("");
                    match container {
                        IrVal::List(items) => {
                            // If `container` is a list of region ids (e.g. from `each_in(entity: "region")`),
                            // check region membership in addition to direct element membership!
                            let in_region = !needle.is_empty()
                                && items.iter().any(|it| {
                                    it.as_str().is_some_and(|rid| {
                                        snap.data
                                            .board
                                            .regions
                                            .get(rid)
                                            .is_some_and(|r| r.card_ids.iter().any(|c| c == needle))
                                    })
                                });
                            IrVal::Bool(in_region || items.iter().any(|x| ir_eq(x, &elem)))
                        }
                        IrVal::Str(zone_or_str) => {
                            if let Some(reg) = snap.data.board.regions.get(&zone_or_str) {
                                IrVal::Bool(reg.card_ids.iter().any(|c| c == needle))
                            } else if let Some(cz) = card_zone_of(snap, needle) {
                                IrVal::Bool(zone_matches(cz, &zone_or_str))
                            } else {
                                IrVal::Bool(zone_or_str == needle)
                            }
                        }
                        _ => IrVal::Bool(false),
                    }
                }
                "add" => {
                    let sum: i64 = arg
                        .as_array()
                        .map(|arr| {
                            arr.iter()
                                .map(|x| eval_expr_with_corpus(snap, defs, corpus, env, x).as_i64())
                                .sum()
                        })
                        .unwrap_or(0);
                    IrVal::Int(sum)
                }
                "sub" => {
                    let Some(arr) = arg.as_array() else {
                        return IrVal::Int(0);
                    };
                    if arr.len() < 2 {
                        return IrVal::Int(0);
                    }
                    let a = eval_expr_with_corpus(snap, defs, corpus, env, &arr[0]).as_i64();
                    let b = eval_expr_with_corpus(snap, defs, corpus, env, &arr[1]).as_i64();
                    IrVal::Int(a - b)
                }
                "mul" => {
                    let prod: i64 = arg
                        .as_array()
                        .map(|arr| {
                            arr.iter()
                                .map(|x| eval_expr_with_corpus(snap, defs, corpus, env, x).as_i64())
                                .product()
                        })
                        .unwrap_or(0);
                    IrVal::Int(prod)
                }
                "div" => {
                    let Some(arr) = arg.as_array() else {
                        return IrVal::Int(0);
                    };
                    if arr.len() < 2 {
                        return IrVal::Int(0);
                    }
                    let a = eval_expr_with_corpus(snap, defs, corpus, env, &arr[0]).as_i64();
                    let b = eval_expr_with_corpus(snap, defs, corpus, env, &arr[1]).as_i64();
                    IrVal::Int(if b == 0 { 0 } else { a / b })
                }
                "min" => {
                    let val = arg
                        .as_array()
                        .and_then(|arr| {
                            arr.iter()
                                .map(|x| eval_expr_with_corpus(snap, defs, corpus, env, x).as_i64())
                                .min()
                        })
                        .unwrap_or(0);
                    IrVal::Int(val)
                }
                "neg" => IrVal::Int(-eval_expr_with_corpus(snap, defs, corpus, env, arg).as_i64()),
                "count" => {
                    let set_val = arg
                        .get("set")
                        .map(|s| eval_expr_with_corpus(snap, defs, corpus, env, s))
                        .unwrap_or_else(|| eval_expr_with_corpus(snap, defs, corpus, env, arg));
                    match set_val {
                        IrVal::List(items) => IrVal::Int(items.len() as i64),
                        IrVal::Map(m) => IrVal::Int(m.len() as i64),
                        IrVal::Int(n) => IrVal::Int(n),
                        IrVal::Str(s) if !s.is_empty() => IrVal::Int(1),
                        _ => IrVal::Int(0),
                    }
                }
                "sum" => {
                    let items = arg
                        .get("over")
                        .map(|o| eval_expr_with_corpus(snap, defs, corpus, env, o).as_id_list())
                        .unwrap_or_default();
                    let bind = arg.get("bind").and_then(Value::as_str).unwrap_or("it");
                    let Some(of_expr) = arg.get("of") else {
                        return IrVal::Int(0);
                    };
                    let mut total = 0i64;
                    let mut child = env.clone();
                    for id in items {
                        child.locals.insert(bind.to_string(), IrVal::Str(id));
                        total += eval_expr_with_corpus(snap, defs, corpus, &child, of_expr).as_i64();
                    }
                    IrVal::Int(total)
                }
                "max_val" => {
                    let items = arg
                        .get("over")
                        .map(|o| eval_expr_with_corpus(snap, defs, corpus, env, o).as_id_list())
                        .unwrap_or_default();
                    let bind = arg.get("bind").and_then(Value::as_str).unwrap_or("it");
                    let Some(of_expr) = arg.get("of") else {
                        return IrVal::Int(0);
                    };
                    let mut best = 0i64;
                    let mut child = env.clone();
                    for (idx, id) in items.into_iter().enumerate() {
                        child.locals.insert(bind.to_string(), IrVal::Str(id));
                        let v = eval_expr_with_corpus(snap, defs, corpus, &child, of_expr).as_i64();
                        if idx == 0 || v > best {
                            best = v;
                        }
                    }
                    IrVal::Int(best)
                }
                "extrema" => {
                    let items = arg
                        .get("over")
                        .map(|o| eval_expr_with_corpus(snap, defs, corpus, env, o).as_id_list())
                        .unwrap_or_default();
                    let bind = arg.get("bind").and_then(Value::as_str).unwrap_or("it");
                    let mode = arg
                        .get("mode")
                        .or_else(|| arg.get("order"))
                        .and_then(Value::as_str)
                        .unwrap_or("max");
                    let Some(of_expr) = arg.get("of").or_else(|| arg.get("by")) else {
                        return IrVal::List(items.into_iter().map(IrVal::Str).collect());
                    };
                    let mut scored: Vec<(String, i64)> = Vec::new();
                    let mut child = env.clone();
                    for id in items {
                        child.locals.insert(bind.to_string(), IrVal::Str(id.clone()));
                        let v = eval_expr_with_corpus(snap, defs, corpus, &child, of_expr).as_i64();
                        scored.push((id, v));
                    }
                    let target = if mode == "min" {
                        scored.iter().map(|(_, v)| *v).min()
                    } else {
                        scored.iter().map(|(_, v)| *v).max()
                    };
                    let out = match target {
                        Some(t) => scored
                            .into_iter()
                            .filter(|(_, v)| *v == t)
                            .map(|(id, _)| IrVal::Str(id))
                            .collect(),
                        None => Vec::new(),
                    };
                    IrVal::List(out)
                }
                "zone_class" => {
                    let z = eval_expr_with_corpus(snap, defs, corpus, env, arg);
                    let raw = z.as_str().unwrap_or("");
                    let place = snap
                        .data
                        .board
                        .regions
                        .get(raw)
                        .map(|r| r.place.as_str())
                        .unwrap_or(raw);
                    IrVal::Str(zone_class_of(place).into())
                }
                "gate_mounted" => {
                    // Check if any active restriction gate blocks the current initiation subject/controller
                    let inv = env
                        .step_env
                        .get("investigator")
                        .and_then(IrVal::as_str)
                        .unwrap_or(&env.controller_id);
                    let ab_kind = env
                        .step_env
                        .get("ability_kind")
                        .and_then(IrVal::as_str)
                        .unwrap_or("");
                    let blocked = snap.data.constraints.policies.values().any(|p| {
                        let PolicyBody::FoldStat { fold } = &p.body else {
                            return false;
                        };
                        if fold.stat == "restriction:forbid_play" && ab_kind == "play" {
                            // Peril exempts the drawer (`except` stored in plan_kind)
                            fold.plan_kind != inv
                        } else if fold.stat == "restriction:forbid_trigger"
                            && matches!(ab_kind, "free" | "reaction")
                        {
                            fold.plan_kind != inv
                        } else {
                            false
                        }
                    });
                    IrVal::Bool(blocked)
                }
                "connected_to" => {
                    let targets = eval_expr_with_corpus(snap, defs, corpus, env, arg).as_id_list();
                    let mut reachable = BTreeSet::new();
                    let mut q = VecDeque::new();
                    for t in targets {
                        if let Some(loc) = resolve_location_of(snap, &t) {
                            if reachable.insert(loc.clone()) {
                                q.push_back(loc);
                            }
                        }
                    }
                    // Undirected BFS over printed + dynamic `connect_locations`
                    while let Some(cur) = q.pop_front() {
                        let cur_conns = match corpus {
                            Some(corp) => crate::ir::constants::effective_location_connections(
                                snap, defs, corp, &cur,
                            ),
                            None => snap
                                .data
                                .board
                                .cards
                                .get(&cur)
                                .map(|cc| cc.connections.clone())
                                .unwrap_or_default(),
                        };
                        for (lid, c) in &snap.data.board.cards {
                            if c.card_type != CardType::Location {
                                continue;
                            }
                            let lid_conns = match corpus {
                                Some(corp) => crate::ir::constants::effective_location_connections(
                                    snap, defs, corp, lid,
                                ),
                                None => c.connections.clone(),
                            };
                            if (lid_conns.iter().any(|x| x == &cur)
                                || cur_conns.iter().any(|x| x == lid))
                                && reachable.insert(lid.clone())
                            {
                                q.push_back(lid.clone());
                            }
                        }
                    }
                    IrVal::List(reachable.into_iter().map(IrVal::Str).collect())
                }
                "prey_designated_target" => {
                    let enemy_id = arg
                        .get("of")
                        .map(|v| eval_expr_with_corpus(snap, defs, corpus, env, v))
                        .and_then(|v| v.as_str().map(ToString::to_string))
                        .unwrap_or_default();
                    let designated = snap
                        .run
                        .memory
                        .get("prey_designated")
                        .and_then(|m| m.get(&enemy_id))
                        .cloned();
                    match designated {
                        Some(inv) if !inv.is_empty() => IrVal::Str(inv),
                        _ => IrVal::Null,
                    }
                }
                "printed_prey" => {
                    let enemy_id = arg
                        .get("of")
                        .map(|v| eval_expr_with_corpus(snap, defs, corpus, env, v))
                        .and_then(|v| v.as_str().map(ToString::to_string))
                        .unwrap_or_default();
                    match crate::prey::prey_of(defs, snap, &enemy_id) {
                        Some(p) => IrVal::Str(format!("{p:?}")),
                        None => IrVal::Null,
                    }
                }
                "collected_reactions" => {
                    let items: Vec<IrVal> = snap
                        .run
                        .focus
                        .response_pool_ids
                        .iter()
                        .cloned()
                        .map(IrVal::Str)
                        .collect();
                    IrVal::List(items)
                }
                "success" => {
                    let expected = arg.as_bool().unwrap_or(true);
                    let actual = env
                        .step_env
                        .get("success")
                        .map(IrVal::as_bool)
                        .or_else(|| snap.run.skill_tests.last().and_then(|st| st.success))
                        .unwrap_or(false);
                    IrVal::Bool(actual == expected)
                }
                "test_kind" => {
                    let expected = arg.as_str().unwrap_or("");
                    let actual = env
                        .step_env
                        .get("test_kind")
                        .and_then(IrVal::as_str)
                        .unwrap_or("");
                    IrVal::Bool(actual == expected)
                }
                "performing_is" => {
                    let target_ref = arg.as_str().unwrap_or("controller");
                    let target_id = env.resolve_ref(snap, target_ref);
                    let perf_id = env.resolve_ref(snap, "performing");
                    IrVal::Bool(ir_eq(&perf_id, &target_id))
                }
                "chronicle_has" => {
                    let needle = eval_expr_with_corpus(snap, defs, corpus, env, arg);
                    let text = needle.as_str().unwrap_or("");
                    let found = snap
                        .data
                        .facts
                        .chronicle
                        .log
                        .iter()
                        .any(|entry| entry.text == text);
                    IrVal::Bool(found)
                }
                "chronicle_count" => {
                    let sec = eval_expr_with_corpus(snap, defs, corpus, env, arg);
                    let prefix = format!("[{}]", sec.as_str().unwrap_or(""));
                    let n = snap
                        .data
                        .facts
                        .chronicle
                        .log
                        .iter()
                        .filter(|e| e.text.starts_with(&prefix))
                        .count();
                    IrVal::Int(n as i64)
                }
                "chronicle_entries" => {
                    let sec = eval_expr_with_corpus(snap, defs, corpus, env, arg);
                    let prefix = format!("[{}] ", sec.as_str().unwrap_or(""));
                    let entries = snap
                        .data
                        .facts
                        .chronicle
                        .log
                        .iter()
                        .filter_map(|e| e.text.strip_prefix(&prefix).map(|s| IrVal::Str(s.into())))
                        .collect();
                    IrVal::List(entries)
                }
                "proj" => eval_proj(snap, defs, corpus, env, arg),
                "char" => eval_char(snap, defs, corpus, env, arg),
                "each_in" => eval_each_in(snap, defs, corpus, env, arg),
                "set" => match arg.as_str() {
                    Some(name) => eval_named_set(snap, name),
                    None => eval_expr_with_corpus(snap, defs, corpus, env, arg),
                },
                "set_union" => {
                    let mut seen = BTreeSet::new();
                    let mut out = Vec::new();
                    if let Some(arr) = arg.as_array() {
                        for item in arr {
                            for id in eval_expr_with_corpus(snap, defs, corpus, env, item).as_id_list() {
                                if seen.insert(id.clone()) {
                                    out.push(IrVal::Str(id));
                                }
                            }
                        }
                    }
                    IrVal::List(out)
                }
                "set_inter" => {
                    let Some(arr) = arg.as_array() else {
                        return IrVal::List(Vec::new());
                    };
                    if arr.is_empty() {
                        return IrVal::List(Vec::new());
                    }
                    let mut acc: Vec<String> =
                        eval_expr_with_corpus(snap, defs, corpus, env, &arr[0]).as_id_list();
                    for next in &arr[1..] {
                        let rhs: BTreeSet<String> =
                            eval_expr_with_corpus(snap, defs, corpus, env, next)
                                .as_id_list()
                                .into_iter()
                                .collect();
                        acc.retain(|id| rhs.contains(id));
                    }
                    IrVal::List(acc.into_iter().map(IrVal::Str).collect())
                }
                "set_diff" => {
                    let base = arg
                        .get("from")
                        .map(|v| eval_expr_with_corpus(snap, defs, corpus, env, v).as_id_list())
                        .unwrap_or_default();
                    let excl: BTreeSet<String> = arg
                        .get("exclude")
                        .map(|v| eval_expr_with_corpus(snap, defs, corpus, env, v).as_id_list())
                        .unwrap_or_default()
                        .into_iter()
                        .collect();
                    IrVal::List(
                        base.into_iter()
                            .filter(|id| !excl.contains(id))
                            .map(IrVal::Str)
                            .collect(),
                    )
                }
                "filter_where" => {
                    let items = arg
                        .get("over")
                        .map(|v| eval_expr_with_corpus(snap, defs, corpus, env, v).as_id_list())
                        .unwrap_or_default();
                    let bind = arg.get("bind").and_then(Value::as_str).unwrap_or("it");
                    let Some(pred) = arg.get("pred") else {
                        return IrVal::List(items.into_iter().map(IrVal::Str).collect());
                    };
                    let mut out = Vec::new();
                    let mut child = env.clone();
                    for id in items {
                        child.locals.insert(bind.to_string(), IrVal::Str(id.clone()));
                        if eval_expr_with_corpus(snap, defs, corpus, &child, pred).as_bool() {
                            out.push(IrVal::Str(id));
                        }
                    }
                    IrVal::List(out)
                }
                "top_card" => {
                    let reg_ids = eval_expr_with_corpus(snap, defs, corpus, env, arg).as_id_list();
                    for rid in reg_ids {
                        if let Some(reg) = snap.data.board.regions.get(&rid) {
                            if let Some(top) = reg.card_ids.first() {
                                return IrVal::Str(top.clone());
                            }
                        } else if let Some(reg) =
                            snap.data.board.regions.values().find(|r| r.place == rid)
                        {
                            if let Some(top) = reg.card_ids.first() {
                                return IrVal::Str(top.clone());
                            }
                        }
                    }
                    // If `arg` resolved to a named set (e.g. `"encounter_deck"`), `top_card` returns its first element
                    if let Some(first_cid) = eval_expr_with_corpus(snap, defs, corpus, env, arg)
                        .as_id_list()
                        .into_iter()
                        .find(|cid| snap.data.board.cards.contains_key(cid))
                    {
                        return IrVal::Str(first_cid);
                    }
                    IrVal::Null
                }
                "shortest_distance" => {
                    let from_ids = arg
                        .get("from")
                        .map(|v| eval_expr_with_corpus(snap, defs, corpus, env, v).as_id_list())
                        .unwrap_or_default();
                    let to_ids = arg
                        .get("to")
                        .map(|v| eval_expr_with_corpus(snap, defs, corpus, env, v).as_id_list())
                        .unwrap_or_default();
                    let mut best: Option<i64> = None;
                    for f in &from_ids {
                        let Some(fl) = resolve_location_of(snap, f) else {
                            continue;
                        };
                        for t in &to_ids {
                            let Some(tl) = resolve_location_of(snap, t) else {
                                continue;
                            };
                            if let Some(d) = shortest_location_distance_with_corpus(
                                snap,
                                Some(defs),
                                corpus,
                                &fl,
                                &tl,
                            ) {
                                best = Some(best.map_or(d, |b| b.min(d)));
                            }
                        }
                    }
                    IrVal::Int(best.unwrap_or(i64::MAX))
                }
                _ => IrVal::from_json(expr),
            }
        }
    }
}

fn eval_named_set(snap: &Snapshot, name: &str) -> IrVal {
    match name {
        "investigators_in_game" => {
            let ids = snap
                .data
                .seats
                .iter()
                .filter(|(_, seat)| !seat.eliminated && !seat.resigned)
                .map(|(id, _)| IrVal::Str(id.clone()))
                .collect();
            IrVal::List(ids)
        }
        "campaign_investigator_cards" => {
            let ids = snap
                .data
                .board
                .cards
                .iter()
                .filter(|(_, c)| c.card_type == CardType::Investigator)
                .map(|(id, _)| IrVal::Str(id.clone()))
                .collect();
            IrVal::List(ids)
        }
        "encounter_deck" | "encounter_discard" | "victory_display" | "collection" => {
            let ids = snap
                .data
                .board
                .regions
                .values()
                .filter(|r| r.place == name)
                .flat_map(|r| r.card_ids.iter().cloned().map(IrVal::Str))
                .collect();
            IrVal::List(ids)
        }
        "doom_in_play" => {
            let mut total = 0i64;
            for r in snap.data.board.regions.values() {
                if r.place == "tokens" {
                    total += i64::from(r.token_stacks.get("doom").copied().unwrap_or(0));
                }
            }
            IrVal::Int(total)
        }
        _ => IrVal::List(Vec::new()),
    }
}

fn eval_proj(
    snap: &Snapshot,
    defs: &DefinitionTable,
    corpus: Option<&IrCorpus>,
    env: &IrEnv,
    arg: &Value,
) -> IrVal {
    let target = arg
        .get("of")
        .map(|v| eval_expr_with_corpus(snap, defs, corpus, env, v))
        .unwrap_or(IrVal::Null);
    let field = arg.get("field").and_then(Value::as_str).unwrap_or("");
    let Some(id) = target.as_str() else {
        return IrVal::Null;
    };

    if let Some(card) = snap.data.board.cards.get(id) {
        match field {
            "card_type" => {
                let s = match card.card_type {
                    CardType::Investigator => "investigator",
                    CardType::Asset => "asset",
                    CardType::Event => "event",
                    CardType::Skill => "skill",
                    CardType::Enemy => "enemy",
                    CardType::Treachery => "treachery",
                    CardType::Location => "location",
                    CardType::Act => "act",
                    CardType::Agenda => "agenda",
                };
                return IrVal::Str(s.into());
            }
            "face" => {
                return IrVal::Str(match card.face {
                    Face::A => "a".into(),
                    Face::B => "b".into(),
                });
            }
            "revealed" => return IrVal::Bool(card.face == Face::A),
            "exhausted" => return IrVal::Bool(card.exhausted),
            "card_code" => return IrVal::Str(card.definition_id.clone()),
            "traits" => {
                let ts = effective_traits(&snap.data, defs, None, id);
                return IrVal::List(ts.into_iter().map(IrVal::Str).collect());
            }
            "keywords" => {
                let blanks = corpus
                    .map(|c| crate::ir::constants::build_blank_table(snap, defs, c));
                let ks = effective_keywords(&snap.data, defs, blanks.as_ref(), id);
                return IrVal::List(ks.into_iter().map(IrVal::Str).collect());
            }
            "is_weakness" => return IrVal::Bool(is_weakness(snap, defs, id)),
            "has_revelation" => {
                let has = corpus.is_some_and(|c| {
                    c.for_card(&card.definition_id)
                        .into_iter()
                        .any(|a| a.ability_kind == "revelation")
                });
                return IrVal::Bool(has);
            }
            "has_objective" => {
                let has = corpus.is_some_and(|c| {
                    c.for_card(&card.definition_id)
                        .into_iter()
                        .any(|a| a.ability_kind == "objective")
                });
                return IrVal::Bool(has);
            }
            "hidden" => {
                let ks = effective_keywords(&snap.data, defs, None, id);
                return IrVal::Bool(ks.contains("hidden"));
            }
            "skip_public_reveal" => {
                let has_pol = snap.data.constraints.policies.values().any(|p| {
                    p.shell.bound_id == id
                        && matches!(&p.body, PolicyBody::FoldStat { fold } if fold.stat == "skip_public_reveal")
                });
                let ks = effective_keywords(&snap.data, defs, None, id);
                return IrVal::Bool(has_pol || ks.contains("hidden"));
            }
            "spawn_override" => {
                let has = snap
                    .run
                    .memory
                    .get("spawn_divert")
                    .and_then(|m| m.get(&format!("{id}:override")))
                    .is_some_and(|v| v == "true");
                return IrVal::Bool(has);
            }
            "spawn_divert" => {
                if let Some(d) = snap
                    .run
                    .memory
                    .get("spawn_divert")
                    .and_then(|m| m.get(&format!("{id}:kind")))
                {
                    return IrVal::Str(d.clone());
                }
                return IrVal::Null;
            }
            "spawn_legal" => {
                if let Some(raw) = snap
                    .run
                    .memory
                    .get("spawn_divert")
                    .and_then(|m| m.get(&format!("{id}:legal")))
                {
                    if raw.is_empty() {
                        return IrVal::List(Vec::new());
                    }
                    return IrVal::List(raw.split(',').map(|s| IrVal::Str(s.into())).collect());
                }
                return IrVal::List(Vec::new());
            }
            "spawn_prey" => {
                if let Some(raw) = snap
                    .run
                    .memory
                    .get("spawn_divert")
                    .and_then(|m| m.get(&format!("{id}:prey")))
                {
                    if raw.is_empty() {
                        return IrVal::List(Vec::new());
                    }
                    return IrVal::List(raw.split(',').map(|s| IrVal::Str(s.into())).collect());
                }
                return IrVal::List(Vec::new());
            }
            "spawn_unengaged" => {
                let has_pol = snap
                    .run
                    .memory
                    .get("spawn_divert")
                    .and_then(|m| m.get(&format!("{id}:kind")))
                    .is_some_and(|v| v == "spawn_unengaged");
                let ks = effective_keywords(&snap.data, defs, None, id);
                return IrVal::Bool(has_pol || ks.contains("aloof") || ks.contains("massive"));
            }
            "has_prey_instruction" | "prey_only_mounted" | "prey_designated_only" => {
                let has = snap
                    .run
                    .memory
                    .get("prey_flags")
                    .and_then(|m| m.get(&format!("{id}:{field}")))
                    .is_some_and(|v| v == "true");
                return IrVal::Bool(has);
            }
            "victory" => return IrVal::Int(i64::from(victory_points(defs, &card.definition_id))),
            "engaged" => {
                let is_eng = snap.data.facts.relations.values().any(|r| match &r.body {
                    crate::world::RelationBody::Engagement {
                        enemy_id,
                        investigator_id,
                    } => enemy_id == id || investigator_id == id,
                    _ => false,
                });
                return IrVal::Bool(is_eng);
            }
            "killed" => {
                let key = format!("killed:{id}");
                return IrVal::Bool(
                    snap.data
                        .facts
                        .chronicle
                        .remembered
                        .get(&key)
                        .is_some_and(|v| v == "true"),
                );
            }
            "insane" => {
                let key = format!("insane:{id}");
                return IrVal::Bool(
                    snap.data
                        .facts
                        .chronicle
                        .remembered
                        .get(&key)
                        .is_some_and(|v| v == "true"),
                );
            }
            _ => {}
        }
    }

    if let Some(reg) = snap.data.board.regions.get(id) {
        if field == "host" {
            let h = if !reg.host_card_id.is_empty() {
                reg.host_card_id.clone()
            } else {
                reg.host_player_id.clone()
            };
            return IrVal::Str(h);
        }
    } else if field == "host" {
        for pref in [
            "transit_",
            "hand_",
            "threat_area_",
            "play_area_",
            "opening_weakness_",
            "mulligan_aside_",
            "investigator_deck_",
            "investigator_discard_",
        ] {
            if let Some(h) = id.strip_prefix(pref) {
                return IrVal::Str(h.into());
            }
        }
    }

    IrVal::Null
}

fn eval_char(
    snap: &Snapshot,
    defs: &DefinitionTable,
    corpus: Option<&IrCorpus>,
    env: &IrEnv,
    arg: &Value,
) -> IrVal {
    let target = arg
        .get("of")
        .map(|v| eval_expr_with_corpus(snap, defs, corpus, env, v))
        .unwrap_or(IrVal::Null);
    let name = arg.get("name").and_then(Value::as_str).unwrap_or("");
    let Some(id) = target.as_str() else {
        return IrVal::Int(0);
    };

    let def_profile = snap
        .data
        .board
        .cards
        .get(id)
        .and_then(|c| defs.get(&c.definition_id));

    let val: i64 = match name {
        "clues" => i64::from(snap.token_on_card(id, "clue")),
        "clue_value" => {
            let base = i64::from(def_profile.map(|p| p.printed_clues).unwrap_or(0));
            let inv_n = snap
                .data
                .seats
                .values()
                .filter(|s| !s.eliminated && !s.resigned)
                .count()
                .max(1) as i64;
            base * inv_n
        }
        "cost" => i64::from(def_profile.and_then(|p| p.cost).unwrap_or(0)),
        "doom_threshold" => i64::from(def_profile.map(|p| p.doom_threshold).unwrap_or(0)),
        "enemy_damage" => i64::from(def_profile.map(|p| p.enemy_damage).unwrap_or(0)),
        "enemy_horror" => i64::from(def_profile.map(|p| p.enemy_horror).unwrap_or(0)),
        "doom" => i64::from(snap.token_on_card(id, "doom")),
        "damage" => i64::from(snap.token_on_card(id, "damage")),
        "horror" => i64::from(snap.token_on_card(id, "horror")),
        "resources" => {
            let owner = snap
                .data
                .board
                .cards
                .get(id)
                .map(|c| c.owner_id.as_str())
                .unwrap_or("");
            let res = snap
                .region_for_place(id, "resource_pool")
                .or_else(|| {
                    snap.data.board.regions.values().find(|r| {
                        r.place == "resource_pool"
                            && (r.host_player_id == id
                                || (!owner.is_empty() && r.host_player_id == owner))
                    })
                })
                .and_then(|r| r.token_stacks.get("resource").copied())
                .unwrap_or_else(|| snap.token_on_card(id, "resource"));
            i64::from(res)
        }
        "actions_remaining" => i64::from(
            snap.data
                .seats
                .get(id)
                .map(|s| s.actions_remaining)
                .unwrap_or(0),
        ),
        "health" => i64::from(def_profile.map(|p| p.health).unwrap_or(0)),
        "sanity" => i64::from(def_profile.map(|p| p.sanity).unwrap_or(0)),
        "remaining_sanity" => {
            let s = def_profile.map(|p| p.sanity).unwrap_or(0);
            let h = snap.token_on_card(id, "horror");
            i64::from((s - h).max(0))
        }
        "willpower" | "intellect" | "combat" | "agility" => i64::from(
            def_profile
                .and_then(|p| p.skills.get(name).copied())
                .unwrap_or(3),
        ),
        "physical_trauma" => snap
            .data
            .facts
            .chronicle
            .remembered
            .get(&format!("physical_trauma:{id}"))
            .and_then(|s| s.parse::<i64>().ok())
            .unwrap_or(0),
        "mental_trauma" => snap
            .data
            .facts
            .chronicle
            .remembered
            .get(&format!("mental_trauma:{id}"))
            .and_then(|s| s.parse::<i64>().ok())
            .unwrap_or(0),
        "unspent_xp" => snap
            .data
            .facts
            .chronicle
            .remembered
            .get(&format!("unspent_xp:{id}"))
            .and_then(|s| s.parse::<i64>().ok())
            .unwrap_or(0),
        other => i64::from(snap.token_on_card(id, other)),
    };
    IrVal::Int(val)
}

fn eval_each_in(
    snap: &Snapshot,
    defs: &DefinitionTable,
    corpus: Option<&IrCorpus>,
    env: &IrEnv,
    spec: &Value,
) -> IrVal {
    // Special Hunter helper: `nearest_by_path_from` + `in`
    if let Some(from_expr) = spec.get("nearest_by_path_from") {
        let from_locs: Vec<String> = eval_expr_with_corpus(snap, defs, corpus, env, from_expr)
            .as_id_list()
            .into_iter()
            .filter_map(|id| resolve_location_of(snap, &id))
            .collect();
        let cand_locs: Vec<String> = spec
            .get("in")
            .map(|v| eval_expr_with_corpus(snap, defs, corpus, env, v).as_id_list())
            .unwrap_or_default()
            .into_iter()
            .filter_map(|id| resolve_location_of(snap, &id))
            .collect();
        let mut best_dist: Option<i64> = None;
        let mut best_locs: Vec<String> = Vec::new();
        for cl in cand_locs {
            let d = from_locs
                .iter()
                .filter_map(|fl| {
                    shortest_location_distance_with_corpus(snap, Some(defs), corpus, fl, &cl)
                })
                .min();
            if let Some(dist) = d {
                match best_dist {
                    None => {
                        best_dist = Some(dist);
                        best_locs = vec![cl];
                    }
                    Some(bd) if dist < bd => {
                        best_dist = Some(dist);
                        best_locs = vec![cl];
                    }
                    Some(bd) if dist == bd => {
                        if !best_locs.contains(&cl) {
                            best_locs.push(cl);
                        }
                    }
                    _ => {}
                }
            }
        }
        return IrVal::List(best_locs.into_iter().map(IrVal::Str).collect());
    }

    // Special Prey helper: `prey_redirect` + `in` (bridges `crate::prey::filter_candidates`)
    if let Some(pr_val) = spec.get("prey_redirect") {
        let cands = spec
            .get("in")
            .map(|v| eval_expr_with_corpus(snap, defs, corpus, env, v).as_id_list())
            .unwrap_or_default();
        let enemy_id = pr_val
            .get("of")
            .map(|v| eval_expr_with_corpus(snap, defs, corpus, env, v))
            .and_then(|v| v.as_str().map(ToString::to_string))
            .unwrap_or_default();
        if !enemy_id.is_empty() {
            if let Some(prey) = crate::prey::prey_of(defs, snap, &enemy_id) {
                let filtered = crate::prey::filter_candidates(snap, defs, &prey, &cands);
                if !filtered.is_empty() {
                    return IrVal::List(filtered.into_iter().map(IrVal::Str).collect());
                }
            }
        }
        return IrVal::List(cands.into_iter().map(IrVal::Str).collect());
    }

    let entity = spec.get("entity").and_then(Value::as_str).unwrap_or("card");

    // Special case: regions
    if entity == "region" {
        let zones: Vec<&str> = spec
            .get("zones")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let host_ids: Vec<String> = spec
            .get("host")
            .map(|h| eval_expr_with_corpus(snap, defs, corpus, env, h).as_id_list())
            .unwrap_or_default();
        let mut out = Vec::new();
        for (rid, reg) in &snap.data.board.regions {
            if !zones.is_empty() && !zones.iter().any(|z| zone_matches(&reg.place, z)) {
                continue;
            }
            if !host_ids.is_empty() {
                let matches_host = host_ids.iter().any(|hid| {
                    reg.host_card_id == *hid
                        || reg.host_player_id == *hid
                        || snap
                            .data
                            .board
                            .cards
                            .get(hid)
                            .is_some_and(|c| !c.owner_id.is_empty() && reg.host_player_id == c.owner_id)
                });
                if !matches_host {
                    continue;
                }
            }
            out.push(IrVal::Str(rid.clone()));
        }
        // Auto-synthesize canonical per-host dynamic region id (e.g. `transit_inv_roland`,
        // `opening_weakness_inv_roland`, `mulligan_aside_inv_roland`) so `move_card` creates it lazily!
        if out.is_empty() && zones.len() == 1 && !host_ids.is_empty() {
            let z = zones[0];
            if matches!(
                z,
                "transit"
                    | "opening_weakness"
                    | "mulligan_aside"
                    | "hand"
                    | "threat_area"
                    | "play_area"
                    | "investigator_deck"
                    | "investigator_discard"
            ) {
                for hid in host_ids {
                    out.push(IrVal::Str(format!("{z}_{hid}")));
                }
            }
        }
        return IrVal::List(out);
    }

    // Special case: amount_leg (for cancel_shares in 01684 etc.)
    if entity == "amount_leg" {
        let legs = spec
            .get("in")
            .map(|v| eval_expr_with_corpus(snap, defs, corpus, env, v).as_id_list())
            .unwrap_or_default();
        return IrVal::List(legs.into_iter().map(IrVal::Str).collect());
    }

    // Build initial candidate card ids by entity kind
    let mut cands: Vec<String> = snap
        .data
        .board
        .cards
        .iter()
        .filter(|(_, c)| match entity {
            "investigator" => c.card_type == CardType::Investigator,
            "location" => c.card_type == CardType::Location,
            "enemy" => c.card_type == CardType::Enemy,
            _ => true,
        })
        .map(|(id, _)| id.clone())
        .collect();

    // Filter: `card_code`
    if let Some(code_val) = spec.get("card_code") {
        let code = eval_expr_with_corpus(snap, defs, corpus, env, code_val);
        let target_code = code.as_str().unwrap_or("");
        cands.retain(|id| {
            snap.data
                .board
                .cards
                .get(id)
                .is_some_and(|c| c.definition_id == target_code)
        });
    }

    // Filter: `card_types`
    if let Some(types_arr) = spec.get("card_types").and_then(Value::as_array) {
        let allowed: BTreeSet<&str> = types_arr.iter().filter_map(Value::as_str).collect();
        cands.retain(|id| {
            let ct = eval_proj(
                snap,
                defs,
                corpus,
                env,
                &serde_json::json!({ "of": { "lit": id }, "field": "card_type" }),
            );
            ct.as_str().is_some_and(|s| allowed.contains(s))
        });
    }

    // Filter: `zones`
    if let Some(zones_arr) = spec.get("zones").and_then(Value::as_array) {
        let zones: Vec<&str> = zones_arr.iter().filter_map(Value::as_str).collect();
        cands.retain(|id| {
            card_zone_of(snap, id).is_some_and(|cz| zones.iter().any(|z| zone_matches(cz, z)))
        });
    }

    // Filter: `in` (region id(s) or named zone)
    if let Some(in_val) = spec.get("in") {
        let in_targets = eval_expr_with_corpus(snap, defs, corpus, env, in_val).as_id_list();
        let mut allowed_cards = BTreeSet::new();
        for t in &in_targets {
            if let Some(reg) = snap.data.board.regions.get(t) {
                for cid in &reg.card_ids {
                    allowed_cards.insert(cid.clone());
                }
            } else {
                // Treat `t` as a zone/place name or card id directly
                let mut matched_zone = false;
                for reg in snap.data.board.regions.values() {
                    if zone_matches(&reg.place, t) {
                        matched_zone = true;
                        for cid in &reg.card_ids {
                            allowed_cards.insert(cid.clone());
                        }
                    }
                }
                if !matched_zone {
                    allowed_cards.insert(t.clone());
                }
            }
        }
        cands.retain(|id| allowed_cards.contains(id));
    }

    // Filter: `at` (location match — location card resolves to itself!)
    if let Some(at_val) = spec.get("at") {
        let at_ids = eval_expr_with_corpus(snap, defs, corpus, env, at_val).as_id_list();
        let target_locs: BTreeSet<String> = at_ids
            .iter()
            .filter_map(|id| resolve_location_of(snap, id))
            .collect();
        cands.retain(|id| {
            resolve_location_of(snap, id).is_some_and(|loc| target_locs.contains(&loc))
        });
    }

    // Filter: `controlled_by`
    if let Some(cb_val) = spec.get("controlled_by") {
        let owners: BTreeSet<String> = eval_expr_with_corpus(snap, defs, corpus, env, cb_val)
            .as_id_list()
            .into_iter()
            .collect();
        cands.retain(|id| {
            owners.contains(id)
                || snap
                    .data
                    .board
                    .cards
                    .get(id)
                    .is_some_and(|c| owners.contains(&c.controller_id))
        });
    }

    // Filter: `controls` (investigator controls target card or IS target card)
    if let Some(ctrl_val) = spec.get("controls") {
        let subj_ids = eval_expr_with_corpus(snap, defs, corpus, env, ctrl_val).as_id_list();
        let controllers: BTreeSet<String> = subj_ids
            .iter()
            .flat_map(|sid| {
                let mut out = vec![sid.clone()];
                if let Some(c) = snap.data.board.cards.get(sid) {
                    if !c.controller_id.is_empty() {
                        out.push(c.controller_id.clone());
                    }
                }
                out
            })
            .collect();
        cands.retain(|id| controllers.contains(id));
    }

    // Filter: `owns` (ignore empty owner_id so encounter cards never falsely match investigators!)
    if let Some(owns_val) = spec.get("owns") {
        let subj_ids = eval_expr_with_corpus(snap, defs, corpus, env, owns_val).as_id_list();
        let owners: BTreeSet<String> = subj_ids
            .iter()
            .filter_map(|sid| {
                snap.data
                    .board
                    .cards
                    .get(sid)
                    .map(|c| c.owner_id.clone())
                    .filter(|o| !o.is_empty())
            })
            .collect();
        cands.retain(|id| {
            !owners.is_empty()
                && (owners.contains(id)
                    || snap
                        .data
                        .board
                        .cards
                        .get(id)
                        .is_some_and(|c| !c.owner_id.is_empty() && owners.contains(&c.owner_id)))
        });
    }

    // Filter: `traits`
    if let Some(traits_arr) = spec.get("traits").and_then(Value::as_array) {
        let req_traits: Vec<&str> = traits_arr.iter().filter_map(Value::as_str).collect();
        cands.retain(|id| {
            let eff = effective_traits(&snap.data, defs, None, id);
            req_traits.iter().all(|t| eff.contains(*t))
        });
    }

    // Filter: `revealed` (only in-play locations can satisfy `revealed: true` when no explicit zone filter is given)
    if let Some(rev) = spec.get("revealed").and_then(Value::as_bool) {
        let explicit_zone = spec.get("zones").is_some() || spec.get("in").is_some();
        cands.retain(|id| {
            let in_play_ok = !rev
                || explicit_zone
                || card_zone_of(snap, id).is_some_and(|cz| zone_class_of(cz) == "in_play");
            in_play_ok
                && snap
                    .data
                    .board
                    .cards
                    .get(id)
                    .is_some_and(|c| (c.face == Face::A) == rev)
        });
    }

    // Filter: `exhausted`
    if let Some(exh) = spec.get("exhausted").and_then(Value::as_bool) {
        cands.retain(|id| {
            snap.data
                .board
                .cards
                .get(id)
                .is_some_and(|c| c.exhausted == exh)
        });
    }

    // Filter: `engaged_with`
    if let Some(ew_val) = spec.get("engaged_with") {
        let targets: BTreeSet<String> = eval_expr_with_corpus(snap, defs, corpus, env, ew_val)
            .as_id_list()
            .into_iter()
            .collect();
        cands.retain(|id| {
            targets
                .iter()
                .any(|t| snap.is_engaged_with(id, t) || snap.is_engaged_with(t, id))
        });
    }

    // Filter: `engaged`
    if let Some(eng) = spec.get("engaged").and_then(Value::as_bool) {
        cands.retain(|id| {
            let is_eng = snap.data.facts.relations.values().any(|r| match &r.body {
                crate::world::RelationBody::Engagement {
                    enemy_id,
                    investigator_id,
                } => enemy_id == id || investigator_id == id,
                _ => false,
            });
            is_eng == eng
        });
    }

    // Filter: `attached_to` (cards sitting in host region `on_{target}`, e.g. `01174` Locked Door)
    if let Some(att_val) = spec.get("attached_to") {
        let host_ids: BTreeSet<String> = eval_expr_with_corpus(snap, defs, corpus, env, att_val)
            .as_id_list()
            .into_iter()
            .collect();
        cands.retain(|id| {
            snap.data.board.regions.values().any(|r| {
                r.place == "on"
                    && host_ids.contains(&r.host_card_id)
                    && r.card_ids.iter().any(|c| c == id)
            })
        });
    }

    // Filter: `printed_prey` (bridges `crate::prey::filter_candidates`, e.g. `01121b` Masked Hunter)
    if let Some(pp_val) = spec.get("printed_prey") {
        let enemy_id = pp_val
            .get("of")
            .map(|v| eval_expr_with_corpus(snap, defs, corpus, env, v))
            .and_then(|v| v.as_str().map(ToString::to_string))
            .unwrap_or_default();
        if !enemy_id.is_empty() {
            if let Some(prey) = crate::prey::prey_of(defs, snap, &enemy_id) {
                let filtered = crate::prey::filter_candidates(snap, defs, &prey, &cands);
                if !filtered.is_empty() {
                    cands = filtered;
                }
            }
        }
    }

    // Filter: `designated_patrol_target` (Patrol keyword target location lookup)
    if let Some(pat_val) = spec.get("designated_patrol_target") {
        let enemy_id = pat_val
            .get("of")
            .map(|v| eval_expr_with_corpus(snap, defs, corpus, env, v))
            .and_then(|v| v.as_str().map(ToString::to_string))
            .unwrap_or_default();
        let target_loc = snap
            .run
            .memory
            .get("patrol_target")
            .and_then(|m| m.get(&enemy_id))
            .cloned()
            .unwrap_or_default();
        if !target_loc.is_empty() {
            cands.retain(|id| id == &target_loc);
        } else {
            cands.clear();
        }
    }

    // Filter: `shortest_distance_eq`
    if let Some(sde) = spec.get("shortest_distance_eq") {
        let to_ids = sde
            .get("to")
            .map(|v| eval_expr_with_corpus(snap, defs, corpus, env, v).as_id_list())
            .unwrap_or_default();
        let target_dist = sde
            .get("equals")
            .map(|v| eval_expr_with_corpus(snap, defs, corpus, env, v).as_i64())
            .unwrap_or(1);
        cands.retain(|id| {
            let Some(from_loc) = resolve_location_of(snap, id) else {
                return false;
            };
            to_ids.iter().any(|t| {
                resolve_location_of(snap, t).and_then(|tl| {
                    shortest_location_distance_with_corpus(snap, Some(defs), corpus, &from_loc, &tl)
                }) == Some(target_dist)
            })
        });
    }

    // Default active filter: investigators exclude eliminated/resigned unless explicit `zones`/`in`
    if entity == "investigator" && spec.get("zones").is_none() && spec.get("in").is_none() {
        cands.retain(|id| {
            snap.data
                .seats
                .get(id)
                .map_or(true, |seat| !seat.eliminated && !seat.resigned)
        });
    }

    IrVal::List(cands.into_iter().map(IrVal::Str).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::characteristic::PrintedProfile;
    use crate::world::{Board, Card, Data, LogEntry, Region, Seat};

    fn test_snap_and_defs() -> (Snapshot, DefinitionTable) {
        let mut cards = BTreeMap::new();
        cards.insert(
            "loc_study".into(),
            Card {
                id: "loc_study".into(),
                definition_id: "01111".into(),
                card_type: CardType::Location,
                face: Face::A,
                connections: vec!["loc_hall".into()],
                ..Card::default()
            },
        );
        cards.insert(
            "loc_hall".into(),
            Card {
                id: "loc_hall".into(),
                definition_id: "01112".into(),
                card_type: CardType::Location,
                face: Face::A,
                connections: vec!["loc_study".into(), "loc_attic".into()],
                ..Card::default()
            },
        );
        cards.insert(
            "loc_attic".into(),
            Card {
                id: "loc_attic".into(),
                definition_id: "01113".into(),
                card_type: CardType::Location,
                face: Face::B,
                connections: vec!["loc_hall".into()],
                ..Card::default()
            },
        );
        cards.insert(
            "inv_roland".into(),
            Card {
                id: "inv_roland".into(),
                definition_id: "01501".into(),
                card_type: CardType::Investigator,
                owner_id: "P1".into(),
                controller_id: "inv_roland".into(),
                ..Card::default()
            },
        );
        cards.insert(
            "enemy_priest".into(),
            Card {
                id: "enemy_priest".into(),
                definition_id: "01116".into(),
                card_type: CardType::Enemy,
                ..Card::default()
            },
        );
        let mut regions = BTreeMap::new();
        regions.insert(
            "on_study".into(),
            Region {
                id: "on_study".into(),
                host_card_id: "loc_study".into(),
                place: "on".into(),
                card_ids: vec!["inv_roland".into()],
                ..Region::default()
            },
        );
        regions.insert(
            "victory_display".into(),
            Region {
                id: "victory_display".into(),
                place: "victory_display".into(),
                card_ids: vec!["enemy_priest".into()],
                ..Region::default()
            },
        );
        let mut seats = BTreeMap::new();
        seats.insert("inv_roland".into(), Seat::fresh(3));
        let mut snap = Snapshot {
            data: Data {
                board: Board { cards, regions },
                seats,
                ..Data::default()
            },
            ..Snapshot::default()
        };
        snap.data.facts.chronicle.log.push(LogEntry {
            text: "your house has burned to the ground".into(),
            round: 1,
        });

        let mut defs = DefinitionTable::default();
        defs.insert(
            "01116",
            PrintedProfile {
                victory: 2,
                traits: BTreeSet::from(["Humanoid".into(), "Monster".into(), "Ghoul".into()]),
                ..PrintedProfile::default()
            },
        );
        (snap, defs)
    }

    #[test]
    fn eval_location_self_resolve_distance_sum_and_chronicle() {
        let (snap, defs) = test_snap_and_defs();
        let env = IrEnv {
            source_card_id: "loc_attic".into(),
            controller_id: "inv_roland".into(),
            ..IrEnv::default()
        };

        // 01113 Attic condition: each_in(location, at: ref(source)) resolves to ["loc_attic"]
        let attic_self = eval_expr(
            &snap,
            &defs,
            &env,
            &serde_json::json!({"each_in": {"entity": "location", "at": {"ref": "source"}}}),
        );
        assert!(ir_eq(&attic_self, &IrVal::Str("loc_attic".into())));

        // BFS shortest_distance_eq = 1 from loc_study finds loc_hall
        let adj = eval_expr(
            &snap,
            &defs,
            &env,
            &serde_json::json!({
                "each_in": {
                    "entity": "location",
                    "shortest_distance_eq": {
                        "to": {"each_in": {"entity": "location", "at": {"ref": "controller"}}},
                        "equals": {"lit": 1}
                    }
                }
            }),
        );
        assert_eq!(adj.as_id_list(), vec!["loc_hall"]);

        // Sum victory points in victory_display == 2
        let vp = eval_expr(
            &snap,
            &defs,
            &env,
            &serde_json::json!({
                "sum": {
                    "over": {"each_in": {"entity": "card", "zones": ["victory_display"]}},
                    "bind": "it",
                    "of": {"proj": {"of": {"var": "it"}, "field": "victory"}}
                }
            }),
        );
        assert_eq!(vp, IrVal::Int(2));

        // Chronicle has
        let burned = eval_expr(
            &snap,
            &defs,
            &env,
            &serde_json::json!({"chronicle_has": "your house has burned to the ground"}),
        );
        assert_eq!(burned, IrVal::Bool(true));
    }
}
