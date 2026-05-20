#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
//! Behavioural tests for the m2-classical contracts.

use m2_classical::{
    contract_marker, rank_with, rank_with_dyn, Coach, EloRanking, Fighter, HardcoreCoach,
    LoggingCoach, Matchmaking, OldSchoolPromoter, PromoterAdapter, WeightClassRanking,
    WinStreakRanking,
};
use proptest::prelude::*;

fn canonical_roster() -> Vec<Fighter> {
    vec![
        Fighter::new("Khabib", 2200, 29, 155),
        Fighter::new("McGregor", 2050, 2, 145),
        Fighter::new("Adesanya", 2150, 6, 185),
    ]
}

// ---------------------------------------------------------------------------
// Fighter row sanity.
// ---------------------------------------------------------------------------

#[test]
fn fighter_new_populates_all_fields() {
    let f = Fighter::new("Khabib", 2200, 29, 155);
    assert_eq!(f.name, "Khabib");
    assert_eq!(f.elo, 2200);
    assert_eq!(f.win_streak, 29);
    assert_eq!(f.weight_lb, 155);
}

#[test]
fn fighter_supports_clone_debug_eq() {
    let f = Fighter::new("Khabib", 2200, 29, 155);
    let g = f.clone();
    assert_eq!(f, g);
    let _ = format!("{f:?}");
}

// ---------------------------------------------------------------------------
// oo-strategy-v1 + oo-trait-substitutability-v1
// ---------------------------------------------------------------------------

#[test]
fn elo_ranking_sorts_descending_by_elo() {
    let out = EloRanking.rank(canonical_roster());
    assert_eq!(out[0].name, "Khabib");
    assert_eq!(out[1].name, "Adesanya");
    assert_eq!(out[2].name, "McGregor");
}

#[test]
fn win_streak_ranking_sorts_descending_by_streak() {
    let out = WinStreakRanking.rank(canonical_roster());
    assert_eq!(out[0].name, "Khabib");
    assert_eq!(out[1].name, "Adesanya");
    assert_eq!(out[2].name, "McGregor");
}

#[test]
fn weight_class_ranking_sorts_ascending_by_weight() {
    let out = WeightClassRanking.rank(canonical_roster());
    assert_eq!(out[0].name, "McGregor");
    assert_eq!(out[1].name, "Khabib");
    assert_eq!(out[2].name, "Adesanya");
}

#[test]
fn rank_with_static_dispatches_to_strategy() {
    let out = rank_with(&EloRanking, canonical_roster());
    assert_eq!(out[0].name, "Khabib");
}

#[test]
fn rank_with_dyn_dispatches_through_vtable() {
    let dyn_ref: &dyn Matchmaking = &WeightClassRanking;
    let out = rank_with_dyn(dyn_ref, canonical_roster());
    assert_eq!(out[0].name, "McGregor");
}

#[test]
fn matchmaking_handles_empty_roster() {
    for s in [
        &EloRanking as &dyn Matchmaking,
        &WinStreakRanking,
        &WeightClassRanking,
    ] {
        assert!(s.rank(Vec::new()).is_empty());
    }
}

#[test]
fn matchmaking_handles_singleton_roster() {
    let one = vec![Fighter::new("solo", 1500, 0, 170)];
    for s in [
        &EloRanking as &dyn Matchmaking,
        &WinStreakRanking,
        &WeightClassRanking,
    ] {
        let out = s.rank(one.clone());
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].name, "solo");
    }
}

proptest! {
    /// FALSIFY-ST-002 + FALSIFY-TS-001: every Matchmaking impl preserves
    /// the set of fighters (no addition, no loss) under random rosters.
    #[test]
    fn ranking_preserves_fighter_set(
        names in proptest::collection::vec("[A-Za-z]{1,8}", 0..16),
        elos in proptest::collection::vec(0u32..3000, 0..16),
        streaks in proptest::collection::vec(0u32..50, 0..16),
        weights in proptest::collection::vec(100u32..300, 0..16),
    ) {
        let n = names.len().min(elos.len()).min(streaks.len()).min(weights.len());
        let roster: Vec<Fighter> = (0..n)
            .map(|i| Fighter::new(&names[i], elos[i], streaks[i], weights[i]))
            .collect();

        for s in [
            &EloRanking as &dyn Matchmaking,
            &WinStreakRanking,
            &WeightClassRanking,
        ] {
            let out = s.rank(roster.clone());
            prop_assert_eq!(out.len(), roster.len());
            // Multiset preservation: same length + every input is somewhere
            // in the output (and vice versa).
            for f in &roster {
                prop_assert!(out.iter().any(|g| g == f));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// oo-decorator-delegation-v1
// ---------------------------------------------------------------------------

proptest! {
    /// FALSIFY-DC-002: the preserved property — return value equals
    /// `inner.motivate(fighter)` — holds across random inputs.
    #[test]
    fn logging_coach_preserves_inner_output(
        fighter in "[A-Za-z]{1,16}",
    ) {
        let inner = HardcoreCoach;
        let wrapped = LoggingCoach::new(HardcoreCoach);
        prop_assert_eq!(wrapped.motivate(&fighter), inner.motivate(&fighter));
    }
}

#[test]
fn logging_coach_logs_exactly_one_entry_per_call() {
    let wrapped = LoggingCoach::new(HardcoreCoach);
    let _ = wrapped.motivate("Khabib");
    let _ = wrapped.motivate("McGregor");
    let _ = wrapped.motivate("Adesanya");
    // FALSIFY-DC-001 spirit: one delegated call per `motivate` call.
    assert_eq!(wrapped.log_snapshot().len(), 3);
    assert!(wrapped.log_snapshot()[0].contains("Khabib"));
    assert!(wrapped.log_snapshot()[1].contains("McGregor"));
    assert!(wrapped.log_snapshot()[2].contains("Adesanya"));
}

#[test]
fn logging_coach_composes() {
    // Decoration is composable per the contract postcondition.
    let doubly = LoggingCoach::new(LoggingCoach::new(HardcoreCoach));
    let out = doubly.motivate("Khabib");
    assert_eq!(out, "Get in there Khabib, no excuses.");
    assert_eq!(doubly.log_snapshot().len(), 1);
}

// ---------------------------------------------------------------------------
// oo-adapter-compatibility-v1
// ---------------------------------------------------------------------------

#[test]
fn old_school_promoter_volume_clamps_to_one_when_zero() {
    let p = OldSchoolPromoter::new(0);
    assert_eq!(p.volume(), 1);
    // volume=1 -> 2 `!` (Python formula `'!' * (self.volume + 1)`).
    assert_eq!(p.hype("hi"), "HI!!");
}

#[test]
fn old_school_promoter_volume_clamps_to_five_when_high() {
    let p = OldSchoolPromoter::new(99);
    assert_eq!(p.volume(), 5);
    // volume=5 -> 6 `!`.
    assert_eq!(p.hype("hi"), "HI!!!!!!");
}

#[test]
fn old_school_promoter_volume_within_range_unchanged() {
    let p = OldSchoolPromoter::new(3);
    assert_eq!(p.volume(), 3);
    // volume=3 -> 4 `!`.
    assert_eq!(p.hype("Khabib"), "KHABIB!!!!");
}

#[test]
fn old_school_promoter_python_parity_volume_one() {
    // Python notebook: `OldSchoolPromoter(volume=1).hype('Khabib') == 'KHABIB!!'`.
    let p = OldSchoolPromoter::new(1);
    assert_eq!(p.hype("Khabib"), "KHABIB!!");
}

proptest! {
    /// FALSIFY-AD-002: round-trip equivalence — the adapter's output
    /// equals what `OldSchoolPromoter::hype` would have produced.
    #[test]
    fn adapter_round_trips_legacy_hype(
        fighter in "[A-Za-z]{1,16}",
        volume in 0u8..=10,
    ) {
        let legacy = OldSchoolPromoter::new(volume);
        let adapter = PromoterAdapter::new(legacy);
        prop_assert_eq!(adapter.motivate(&fighter), legacy.hype(&fighter));
        // Documented observable property of `Coach`: output contains
        // the (uppercased) fighter as a substring.
        prop_assert!(adapter.motivate(&fighter).contains(&fighter.to_uppercase()));
    }
}

#[test]
fn marker_matches_binding_yaml() {
    assert_eq!(
        contract_marker(),
        "contract: oo-strategy-v1 holds \u{2014} OK"
    );
}
