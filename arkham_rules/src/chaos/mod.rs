//! Chaos bag + symbol lookup (AHLP-26 P4 · design/05).
//!
//! Deterministic draw (front of `tokens`). ST.3 moves bag → `revealed`;
//! ST.4 nest applies symbol effects (bless/curse builtins + [`SymbolTable`]).
//! Reveal another is handled by the skill-test ST.4 nest path — not here as a while.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ChaosToken {
    pub id: String,
    /// `numeric` | `bless` | `curse` | `skull` | `cultist` | `tablet` | `elder_thing` |
    /// `autofail` | `eldersign` | …
    pub kind: String,
    pub modifier: i32,
    pub reveal_another: bool,
    pub return_to_pool: bool,
}

impl ChaosToken {
    pub fn numeric(id: impl Into<String>, modifier: i32) -> Self {
        Self {
            id: id.into(),
            kind: "numeric".into(),
            modifier,
            ..Self::default()
        }
    }

    pub fn symbol(id: impl Into<String>, kind: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            kind: kind.into(),
            ..Self::default()
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ChaosBag {
    pub tokens: Vec<ChaosToken>,
    pub revealed: Vec<ChaosToken>,
    pub pool: Vec<ChaosToken>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SymbolEffect {
    pub modifier: i32,
    pub reveal_another: bool,
    pub return_to_pool: bool,
    pub auto_fail: bool,
}

/// Scenario / elder-sign style symbol rows keyed by token kind.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SymbolTable {
    pub by_kind: BTreeMap<String, SymbolEffect>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SymbolApply {
    pub modifier: i32,
    pub reveal_another: bool,
    pub auto_fail: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChaosError {
    EmptyBag,
}

impl ChaosBag {
    pub fn with_tokens(tokens: Vec<ChaosToken>) -> Self {
        Self {
            tokens,
            revealed: Vec::new(),
            pool: Vec::new(),
        }
    }

    /// ST.3: draw front token into revealed working area.
    pub fn reveal_one(&mut self) -> Result<&ChaosToken, ChaosError> {
        if self.tokens.is_empty() {
            return Err(ChaosError::EmptyBag);
        }
        let tok = self.tokens.remove(0);
        self.revealed.push(tok);
        Ok(self.revealed.last().unwrap())
    }

    /// ST.8: return revealed — pool if `return_to_pool`, else back of bag.
    pub fn return_all_revealed(&mut self) {
        let revealed = std::mem::take(&mut self.revealed);
        for tok in revealed {
            if tok.return_to_pool {
                self.pool.push(tok);
            } else {
                self.tokens.push(tok);
            }
        }
    }
}

/// Resolve implicit symbol ability payload onto the token (mutates flags).
/// Bless/Curse are rules builtins (RR); then [`SymbolTable`]; numeric keeps printed modifier.
pub fn apply_symbol_ability(token: &mut ChaosToken, table: &SymbolTable) -> SymbolApply {
    match token.kind.as_str() {
        "bless" => {
            token.modifier = 2;
            token.reveal_another = true;
            token.return_to_pool = true;
            return SymbolApply {
                modifier: 2,
                reveal_another: true,
                auto_fail: false,
            };
        }
        "curse" => {
            token.modifier = -2;
            token.reveal_another = true;
            token.return_to_pool = true;
            return SymbolApply {
                modifier: -2,
                reveal_another: true,
                auto_fail: false,
            };
        }
        "autofail" => {
            token.reveal_another = false;
            return SymbolApply {
                modifier: 0,
                reveal_another: false,
                auto_fail: true,
            };
        }
        "numeric" => {
            return SymbolApply {
                modifier: token.modifier,
                reveal_another: false,
                auto_fail: false,
            };
        }
        _ => {}
    }
    if let Some(fx) = table.by_kind.get(&token.kind) {
        token.modifier = fx.modifier;
        token.reveal_another = fx.reveal_another;
        token.return_to_pool = fx.return_to_pool;
        return SymbolApply {
            modifier: fx.modifier,
            reveal_another: fx.reveal_another,
            auto_fail: fx.auto_fail,
        };
    }
    // Unknown symbol: no effect.
    SymbolApply::default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reveal_and_return_to_bag() {
        let mut bag = ChaosBag::with_tokens(vec![
            ChaosToken::numeric("n1", 1),
            ChaosToken::numeric("n0", 0),
        ]);
        bag.reveal_one().unwrap();
        assert_eq!(bag.revealed.len(), 1);
        assert_eq!(bag.tokens.len(), 1);
        bag.return_all_revealed();
        assert!(bag.revealed.is_empty());
        assert_eq!(bag.tokens.len(), 2);
        assert_eq!(bag.tokens[1].id, "n1");
    }

    #[test]
    fn bless_applies_and_pools_on_return() {
        let mut bag = ChaosBag::with_tokens(vec![ChaosToken::symbol("b1", "bless")]);
        bag.reveal_one().unwrap();
        let table = SymbolTable::default();
        let applied = apply_symbol_ability(&mut bag.revealed[0], &table);
        assert_eq!(applied.modifier, 2);
        assert!(applied.reveal_another);
        bag.return_all_revealed();
        assert!(bag.tokens.is_empty());
        assert_eq!(bag.pool.len(), 1);
    }
}
