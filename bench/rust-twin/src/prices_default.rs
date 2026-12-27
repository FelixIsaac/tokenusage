//! Same as `blood/tu/prices_default.blood`.
use crate::prices::*;

pub fn default_prices() -> Vec<(String, Rate)> {
    vec![
        ("claude-opus".to_string(), Rate { base: Rates { inp: 15.0, out: 75.0, cw: 18.75, cw1: 30.0, cr: 1.5, rs: 0.0 }, fast: None, ultra: None, tiers: vec![], long: None }),
        ("claude-sonnet".to_string(), Rate { base: Rates { inp: 3.0, out: 15.0, cw: 3.75, cw1: 6.0, cr: 0.3, rs: 0.0 }, fast: None, ultra: None, tiers: vec![], long: None }),
        ("claude-haiku".to_string(), Rate { base: Rates { inp: 0.8, out: 4.0, cw: 1.0, cw1: 1.6, cr: 0.08, rs: 0.0 }, fast: None, ultra: None, tiers: vec![], long: None }),
        ("claude-3-7-sonnet".to_string(), Rate { base: Rates { inp: 3.0, out: 15.0, cw: 3.75, cw1: 6.0, cr: 0.3, rs: 0.0 }, fast: None, ultra: None, tiers: vec![], long: None }),
        ("claude-3-5-sonnet".to_string(), Rate { base: Rates { inp: 3.0, out: 15.0, cw: 3.75, cw1: 6.0, cr: 0.3, rs: 0.0 }, fast: None, ultra: None, tiers: vec![], long: None }),
        ("claude-3-5-haiku".to_string(), Rate { base: Rates { inp: 0.8, out: 4.0, cw: 1.0, cw1: 1.6, cr: 0.08, rs: 0.0 }, fast: None, ultra: None, tiers: vec![], long: None }),
        ("claude-3-haiku".to_string(), Rate { base: Rates { inp: 0.25, out: 1.25, cw: 0.3, cw1: 0.5, cr: 0.03, rs: 0.0 }, fast: None, ultra: None, tiers: vec![], long: None }),
        ("claude-3-opus".to_string(), Rate { base: Rates { inp: 15.0, out: 75.0, cw: 18.75, cw1: 30.0, cr: 1.5, rs: 0.0 }, fast: None, ultra: None, tiers: vec![], long: None }),
        ("gemini-3.1-pro".to_string(), Rate { base: Rates { inp: 2.0, out: 12.0, cw: 0.0, cw1: 0.0, cr: 0.2, rs: 0.0 }, fast: None, ultra: None, tiers: vec![], long: None }),
        ("gemini-3-pro".to_string(), Rate { base: Rates { inp: 1.25, out: 5.0, cw: 0.0, cw1: 0.0, cr: 0.3, rs: 0.0 }, fast: None, ultra: None, tiers: vec![], long: None }),
        ("gemini-3.6-flash".to_string(), Rate { base: Rates { inp: 0.1, out: 0.4, cw: 0.0, cw1: 0.0, cr: 0.025, rs: 0.0 }, fast: None, ultra: None, tiers: vec![], long: None }),
        ("gemini-2.5-flash".to_string(), Rate { base: Rates { inp: 0.1, out: 0.4, cw: 0.0, cw1: 0.0, cr: 0.025, rs: 0.0 }, fast: None, ultra: None, tiers: vec![], long: None }),
        ("gemini-flash".to_string(), Rate { base: Rates { inp: 0.1, out: 0.4, cw: 0.0, cw1: 0.0, cr: 0.025, rs: 0.0 }, fast: None, ultra: None, tiers: vec![], long: None }),
        ("gemini-pro".to_string(), Rate { base: Rates { inp: 1.25, out: 5.0, cw: 0.0, cw1: 0.0, cr: 0.3, rs: 0.0 }, fast: None, ultra: None, tiers: vec![], long: None }),
        ("gpt-5-codex".to_string(), Rate { base: Rates { inp: 1.5, out: 6.0, cw: 0.0, cw1: 0.0, cr: 0.0, rs: 0.0 }, fast: None, ultra: None, tiers: vec![], long: None }),
        ("gpt-5".to_string(), Rate { base: Rates { inp: 1.25, out: 10.0, cw: 0.0, cw1: 0.0, cr: 0.0, rs: 0.0 }, fast: None, ultra: None, tiers: vec![], long: None }),
        ("grok-4.5".to_string(), Rate { base: Rates { inp: 2.0, out: 6.0, cw: 0.0, cw1: 0.0, cr: 0.3, rs: 0.0 }, fast: None, ultra: None, tiers: vec![], long: Some(Long { over: 200000, base: Rates { inp: 4.0, out: 12.0, cw: 0.0, cw1: 0.0, cr: 0.6, rs: 0.0 } }) }),
        ("grok-4.6".to_string(), Rate { base: Rates { inp: 2.0, out: 6.0, cw: 0.0, cw1: 0.0, cr: 0.5, rs: 0.0 }, fast: None, ultra: None, tiers: vec![], long: Some(Long { over: 200000, base: Rates { inp: 4.0, out: 12.0, cw: 0.0, cw1: 0.0, cr: 1.0, rs: 0.0 } }) }),
        ("claude-opus-5-5".to_string(), Rate { base: Rates { inp: 4.0, out: 20.0, cw: 5.0, cw1: 8.0, cr: 0.2, rs: 0.0 }, fast: Some(Rates { inp: 8.0, out: 40.0, cw: 10.0, cw1: 16.0, cr: 0.4, rs: 0.0 }), ultra: None, tiers: vec![], long: None }),
        ("gpt-5.4".to_string(), Rate { base: Rates { inp: 2.5, out: 15.0, cw: 0.0, cw1: 0.0, cr: 0.25, rs: 0.0 }, fast: Some(Rates { inp: 5.0, out: 30.0, cw: 0.0, cw1: 0.0, cr: 0.5, rs: 0.0 }), ultra: None, tiers: vec![Tier { over: 272000, base: Rates { inp: 5.0, out: 22.5, cw: 0.0, cw1: 0.0, cr: 0.5, rs: 0.0 }, fast: Some(Rates { inp: 10.0, out: 45.0, cw: 0.0, cw1: 0.0, cr: 1.0, rs: 0.0 }), ultra: None }], long: None }),
        ("gpt-5.3-codex".to_string(), Rate { base: Rates { inp: 1.75, out: 14.0, cw: 0.0, cw1: 0.0, cr: 0.175, rs: 0.0 }, fast: Some(Rates { inp: 3.5, out: 28.0, cw: 0.0, cw1: 0.0, cr: 0.35, rs: 0.0 }), ultra: None, tiers: vec![], long: None }),
    ]
}
