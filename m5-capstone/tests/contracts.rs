#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
//! Behavioural tests for the m5-capstone Cornerman hierarchy.

use m5_capstone::{
    contract_marker, Cornerman, CornermanError, FighterCorner, GrapplingCoach, HeadCoach,
    StrikingCoach,
};
use proptest::prelude::*;

// ---------------------------------------------------------------------------
// Per-impl smoke tests.
// ---------------------------------------------------------------------------

#[test]
fn head_coach_advises_with_fighter_name() {
    let c = HeadCoach::new("Khabib");
    let out = c.advise(3).expect("valid round");
    assert_eq!(out, "head[Khabib] R3: control the cage, breathe.");
}

#[test]
fn striking_coach_advises_with_focus() {
    let c = StrikingCoach::new("jab-cross");
    let out = c.advise(3).expect("valid round");
    assert_eq!(out, "striking[jab-cross] R3: jab high, kick low.");
}

#[test]
fn grappling_coach_advises_with_style() {
    let c = GrapplingCoach::new("Sambo");
    let out = c.advise(3).expect("valid round");
    assert_eq!(out, "grappling[Sambo] R3: posture in guard, hunt the back.");
}

#[test]
fn all_cornermen_share_invalid_round_error_class() {
    let c1 = HeadCoach::new("Khabib");
    let c2 = StrikingCoach::new("jab-cross");
    let c3 = GrapplingCoach::new("Sambo");
    assert_eq!(c1.advise(0), Err(CornermanError::InvalidRound));
    assert_eq!(c2.advise(0), Err(CornermanError::InvalidRound));
    assert_eq!(c3.advise(0), Err(CornermanError::InvalidRound));
}

#[test]
fn cornerman_error_renders_human_message() {
    let e = CornermanError::InvalidRound;
    assert_eq!(format!("{e}"), "invalid round");
    let _ = format!("{e:?}");
    let as_err: &dyn std::error::Error = &e;
    assert!(as_err.source().is_none());
}

#[test]
fn cornerman_structs_are_clone_and_debug() {
    let h = HeadCoach::new("Khabib");
    let h2 = h.clone();
    assert_eq!(h.advise(1), h2.advise(1));
    let _ = format!("{h:?}");

    let s = StrikingCoach::new("jab");
    let s2 = s.clone();
    assert_eq!(s.advise(1), s2.advise(1));
    let _ = format!("{s:?}");

    let g = GrapplingCoach::new("Sambo");
    let g2 = g.clone();
    assert_eq!(g.advise(1), g2.advise(1));
    let _ = format!("{g:?}");
}

// ---------------------------------------------------------------------------
// FighterCorner composition.
// ---------------------------------------------------------------------------

#[test]
fn fighter_corner_default_is_empty() {
    let c = FighterCorner::default();
    assert!(c.is_empty());
    assert_eq!(c.len(), 0);
}

#[test]
fn fighter_corner_new_is_empty() {
    let c = FighterCorner::new();
    assert!(c.is_empty());
    assert_eq!(c.len(), 0);
}

#[test]
fn fighter_corner_debug_renders_count() {
    let mut c = FighterCorner::new();
    c.add(Box::new(HeadCoach::new("Khabib")));
    let s = format!("{c:?}");
    assert!(s.contains("cornerman_count"));
}

#[test]
fn advise_all_returns_one_result_per_cornerman() {
    let mut c = FighterCorner::new();
    c.add(Box::new(HeadCoach::new("Khabib")));
    c.add(Box::new(StrikingCoach::new("jab-cross")));
    c.add(Box::new(GrapplingCoach::new("Sambo")));
    assert_eq!(c.len(), 3);
    assert!(!c.is_empty());

    let results = c.advise_all(3);
    assert_eq!(results.len(), 3);
    assert!(results.iter().all(Result::is_ok));

    // Spec: per-cornerman prefixes survive boxing through `dyn Cornerman`.
    assert!(results[0].as_ref().expect("ok").starts_with("head["));
    assert!(results[1].as_ref().expect("ok").starts_with("striking["));
    assert!(results[2].as_ref().expect("ok").starts_with("grappling["));
}

#[test]
fn advise_all_on_empty_corner_returns_empty_vec() {
    let c = FighterCorner::new();
    let results = c.advise_all(5);
    assert!(results.is_empty());
}

#[test]
fn advise_all_with_invalid_round_returns_all_err() {
    let mut c = FighterCorner::new();
    c.add(Box::new(HeadCoach::new("Khabib")));
    c.add(Box::new(StrikingCoach::new("jab")));
    c.add(Box::new(GrapplingCoach::new("Sambo")));
    let results = c.advise_all(0);
    assert_eq!(results.len(), 3);
    assert!(results.iter().all(Result::is_err));
    for r in results {
        assert_eq!(r, Err(CornermanError::InvalidRound));
    }
}

// ---------------------------------------------------------------------------
// Proptest: substitutability of the three impls under advise_all.
// ---------------------------------------------------------------------------

proptest! {
    /// On any positive round, all three cornermen produce `Ok(line)`
    /// where `line` contains `R<round>` as a substring.
    #[test]
    fn all_three_impls_produce_grounded_lines(
        round in 1u32..=12,
    ) {
        let c1 = HeadCoach::new("Khabib");
        let c2 = StrikingCoach::new("jab");
        let c3 = GrapplingCoach::new("Sambo");

        let r1 = c1.advise(round).expect("positive round");
        let r2 = c2.advise(round).expect("positive round");
        let r3 = c3.advise(round).expect("positive round");

        let stamp = format!("R{round}");
        prop_assert!(r1.contains(&stamp));
        prop_assert!(r2.contains(&stamp));
        prop_assert!(r3.contains(&stamp));
    }
}

#[test]
fn marker_matches_binding_yaml() {
    assert_eq!(
        contract_marker(),
        "contract: oo-trait-substitutability-v1 holds \u{2014} OK"
    );
}
