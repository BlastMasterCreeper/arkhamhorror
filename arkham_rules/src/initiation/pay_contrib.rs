//! Shared resource-cost contribution (08016-shaped).
//!
//! **Not** FoldCost: FoldCost stacks the *amount* (MOD-Q-COST). Contribution
//! decides **who pays** that amount after FoldCost. Same PI pattern as AmountPlan
//! Assign: confirm legs → settle TransferToken[]; overdue uses greedy default.
//!
//! Anchor **08016** Bob Jenkins: "(Both investigators may spend resources to pay its cost)".
//! FAQ: group-pay instruction → each named investigator may contribute.
//! Default sole-payer path unchanged when `copayers` empty.

use crate::intent::Intent;
use crate::world::{Data, TOKEN_SUPPLY};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PayContribError {
    SumMismatch { expected: i32, got: i32 },
    NegativeAmount,
    NotCandidate(String),
    InsufficientPool { player_id: String, have: i32, need: i32 },
    MissingResourcePool(String),
    CombinedInsufficient { have: i32, need: i32 },
}

/// Ordered payer list: primary first, then copayers (dedup).
pub fn payer_roster(primary: &str, copayers: &[String]) -> Vec<String> {
    let mut out = vec![primary.to_string()];
    for id in copayers {
        if id != primary && !out.iter().any(|x| x == id) {
            out.push(id.clone());
        }
    }
    out
}

fn resources_of(data: &Data, player_id: &str) -> i32 {
    data.board
        .regions
        .values()
        .find(|r| r.host_player_id == player_id && r.place == "resource_pool")
        .and_then(|r| r.token_stacks.get("resource").copied())
        .unwrap_or(0)
}

fn pool_id(data: &Data, player_id: &str) -> Option<String> {
    data.board.regions.iter().find_map(|(id, r)| {
        if r.host_player_id == player_id && r.place == "resource_pool" {
            Some(id.clone())
        } else {
            None
        }
    })
}

/// Validity: combined pools of `roster` cover `need`.
pub fn can_pay_among(data: &Data, roster: &[String], need: i32) -> Result<(), PayContribError> {
    if need <= 0 {
        return Ok(());
    }
    let mut have = 0;
    for id in roster {
        pool_id(data, id).ok_or_else(|| PayContribError::MissingResourcePool(id.clone()))?;
        have += resources_of(data, id);
    }
    if have < need {
        return Err(PayContribError::CombinedInsufficient { have, need });
    }
    Ok(())
}

/// PI confirm: parts must sum to `need`, each id ∈ roster, each ≤ that pool.
/// Empty `parts` → [`default_resource_contrib`] (overdue / headless).
pub fn assign_resource_contrib(
    data: &Data,
    roster: &[String],
    need: i32,
    parts: &[(String, i32)],
) -> Result<Vec<(String, i32)>, PayContribError> {
    can_pay_among(data, roster, need)?;
    let parts: Vec<(String, i32)> = if parts.is_empty() {
        default_resource_contrib(data, roster, need)?
    } else {
        parts.to_vec()
    };
    let sum: i32 = parts.iter().map(|(_, n)| *n).sum();
    if sum != need {
        return Err(PayContribError::SumMismatch {
            expected: need,
            got: sum,
        });
    }
    for (id, n) in &parts {
        if *n < 0 {
            return Err(PayContribError::NegativeAmount);
        }
        if !roster.iter().any(|c| c == id) {
            return Err(PayContribError::NotCandidate(id.clone()));
        }
        let have = resources_of(data, id);
        if *n > have {
            return Err(PayContribError::InsufficientPool {
                player_id: id.clone(),
                have,
                need: *n,
            });
        }
    }
    Ok(parts.into_iter().filter(|(_, n)| *n > 0).collect())
}

/// Greedy default: primary then copayers each pay `min(have, remaining)`.
pub fn default_resource_contrib(
    data: &Data,
    roster: &[String],
    need: i32,
) -> Result<Vec<(String, i32)>, PayContribError> {
    can_pay_among(data, roster, need)?;
    let mut left = need;
    let mut out = Vec::new();
    for id in roster {
        if left <= 0 {
            break;
        }
        let take = resources_of(data, id).min(left);
        if take > 0 {
            out.push((id.clone(), take));
            left -= take;
        }
    }
    if left != 0 {
        return Err(PayContribError::CombinedInsufficient {
            have: need - left,
            need,
        });
    }
    Ok(out)
}

/// Settlement intents: each leg → TransferToken pool → `$supply`.
pub fn settle_resource_contrib(
    data: &Data,
    parts: &[(String, i32)],
) -> Result<Vec<Intent>, PayContribError> {
    let mut out = Vec::new();
    for (player_id, amount) in parts {
        if *amount <= 0 {
            continue;
        }
        let from = pool_id(data, player_id)
            .ok_or_else(|| PayContribError::MissingResourcePool(player_id.clone()))?;
        out.push(Intent::TransferToken {
            token_type: "resource".into(),
            amount: *amount,
            from_region: from,
            to_region: TOKEN_SUPPLY.into(),
        });
    }
    Ok(out)
}

/// Full thin path: assign (or default) → settle intents.
pub fn resource_pay_intents(
    data: &Data,
    primary: &str,
    copayers: &[String],
    need: i32,
    parts: &[(String, i32)],
) -> Result<Vec<Intent>, PayContribError> {
    if need <= 0 {
        return Ok(vec![]);
    }
    let roster = payer_roster(primary, copayers);
    let legs = assign_resource_contrib(data, &roster, need, parts)?;
    settle_resource_contrib(data, &legs)
}

/// Gate payload for shared-resource PI (interaction only — no Data write).
#[derive(Clone, Debug)]
pub struct PayContribChoiceRequest {
    pub need: i32,
    pub roster: Vec<String>,
    /// Snapshot pool amounts at offer time (UI hint; Pay re-checks).
    pub pool_have: Vec<(String, i32)>,
    pub default_legs: Vec<(String, i32)>,
    /// True when ≥2 roster members have resources (or need requires split awareness).
    pub requires_prompt: bool,
}

/// Offer PayContribution PI. Always prompts when `roster.len() > 1` and `need > 0`.
pub fn offer_pay_contrib_choice(
    data: &Data,
    primary: &str,
    copayers: &[String],
    need: i32,
) -> Result<PayContribChoiceRequest, PayContribError> {
    let roster = payer_roster(primary, copayers);
    can_pay_among(data, &roster, need)?;
    let pool_have: Vec<(String, i32)> = roster
        .iter()
        .map(|id| (id.clone(), resources_of(data, id)))
        .collect();
    let default_legs = default_resource_contrib(data, &roster, need)?;
    let funded = pool_have.iter().filter(|(_, n)| *n > 0).count();
    Ok(PayContribChoiceRequest {
        need,
        roster,
        pool_have,
        default_legs,
        requires_prompt: need > 0 && funded > 1,
    })
}

/// Confirm legs (player pick). Empty `parts` → default_legs. Pure validation.
pub fn confirm_pay_contrib_choice(
    data: &Data,
    request: &PayContribChoiceRequest,
    parts: &[(String, i32)],
) -> Result<Vec<(String, i32)>, PayContribError> {
    let use_parts = if parts.is_empty() {
        request.default_legs.as_slice()
    } else {
        parts
    };
    assign_resource_contrib(data, &request.roster, request.need, use_parts)
}

/// `Some(parts)` = player confirm; `None` = overdue / headless default.
pub fn resolve_pay_contrib_choice(
    data: &Data,
    request: &PayContribChoiceRequest,
    chosen: Option<&[(String, i32)]>,
) -> Result<Vec<(String, i32)>, PayContribError> {
    match chosen {
        Some(parts) => confirm_pay_contrib_choice(data, request, parts),
        None => confirm_pay_contrib_choice(data, request, &[]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intent::commit;
    use crate::world::{Board, Region, Snapshot};
    use std::collections::BTreeMap;

    fn dual_pool_snap(p1: i32, p2: i32) -> Snapshot {
        let mut regions = BTreeMap::new();
        regions.insert(
            "pool_P1".into(),
            Region {
                id: "pool_P1".into(),
                place: "resource_pool".into(),
                host_player_id: "P1".into(),
                token_stacks: BTreeMap::from([("resource".into(), p1)]),
                ..Region::default()
            },
        );
        regions.insert(
            "pool_P2".into(),
            Region {
                id: "pool_P2".into(),
                place: "resource_pool".into(),
                host_player_id: "P2".into(),
                token_stacks: BTreeMap::from([("resource".into(), p2)]),
                ..Region::default()
            },
        );
        Snapshot {
            data: Data {
                board: Board {
                    regions,
                    ..Board::default()
                },
                ..Data::default()
            },
            ..Snapshot::default()
        }
    }

    #[test]
    fn anchor_08016_combined_can_pay_when_neither_alone() {
        let snap = dual_pool_snap(2, 2);
        let roster = payer_roster("P1", &["P2".into()]);
        // need 3: neither alone, together ok
        assert!(can_pay_among(&snap.data, &roster, 3).is_ok());
        assert!(can_pay_among(&snap.data, &["P1".into()], 3).is_err());
    }

    #[test]
    fn anchor_08016_pi_split_then_settle() {
        let snap = dual_pool_snap(5, 5);
        let intents =
            resource_pay_intents(&snap.data, "P1", &["P2".into()], 4, &[("P1".into(), 1), ("P2".into(), 3)])
                .unwrap();
        assert_eq!(intents.len(), 2);
        let (out, report) = commit(snap, &intents).unwrap();
        assert!(report.created);
        assert_eq!(
            out.data.board.regions["pool_P1"].token_stacks["resource"],
            4
        );
        assert_eq!(
            out.data.board.regions["pool_P2"].token_stacks["resource"],
            2
        );
    }

    #[test]
    fn default_greedy_primary_first() {
        let snap = dual_pool_snap(2, 5);
        let legs = default_resource_contrib(
            &snap.data,
            &payer_roster("P1", &["P2".into()]),
            4,
        )
        .unwrap();
        assert_eq!(legs, vec![("P1".into(), 2), ("P2".into(), 2)]);
    }

    #[test]
    fn zero_from_one_side_allowed() {
        let snap = dual_pool_snap(5, 5);
        let legs = assign_resource_contrib(
            &snap.data,
            &payer_roster("P1", &["P2".into()]),
            3,
            &[("P1".into(), 3), ("P2".into(), 0)],
        )
        .unwrap();
        assert_eq!(legs, vec![("P1".into(), 3)]);
    }

    #[test]
    fn offer_pay_contrib_prompts_when_two_funded() {
        let snap = dual_pool_snap(2, 2);
        let req = offer_pay_contrib_choice(&snap.data, "P1", &["P2".into()], 3).unwrap();
        assert!(req.requires_prompt);
        assert_eq!(req.need, 3);
        let legs = resolve_pay_contrib_choice(&snap.data, &req, None).unwrap();
        assert_eq!(legs, vec![("P1".into(), 2), ("P2".into(), 1)]);
    }
}
