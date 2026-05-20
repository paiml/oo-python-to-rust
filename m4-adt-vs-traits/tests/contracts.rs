#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
//! Behavioural tests for the m4-adt-vs-traits crate.

use m4_adt_vs_traits::{
    contract_marker, points, points_dyn, DecisionWinT, FightWin, HasPoints, KnockoutWinT,
    SubmissionWinT,
};
use proptest::prelude::*;

// ---------------------------------------------------------------------------
// Closed-set ADT — point formulas.
// ---------------------------------------------------------------------------

#[test]
fn knockout_round_one_is_twenty_five_points() {
    assert_eq!(points(&FightWin::Knockout { round: 1 }), 25);
}

#[test]
fn knockout_round_two_is_twenty_points() {
    assert_eq!(points(&FightWin::Knockout { round: 2 }), 20);
}

#[test]
fn knockout_round_five_is_five_points() {
    assert_eq!(points(&FightWin::Knockout { round: 5 }), 5);
}

#[test]
fn submission_round_one_is_twenty_points() {
    assert_eq!(points(&FightWin::Submission { round: 1 }), 20);
}

#[test]
fn submission_round_two_is_sixteen_points() {
    assert_eq!(points(&FightWin::Submission { round: 2 }), 16);
}

#[test]
fn submission_round_five_is_four_points() {
    assert_eq!(points(&FightWin::Submission { round: 5 }), 4);
}

#[test]
fn decision_returns_score_diff_directly() {
    assert_eq!(points(&FightWin::Decision { score_diff: 0 }), 0);
    assert_eq!(points(&FightWin::Decision { score_diff: 3 }), 3);
    assert_eq!(points(&FightWin::Decision { score_diff: 12 }), 12);
}

#[test]
fn fight_win_method_form_matches_free_function() {
    let cases = [
        FightWin::Knockout { round: 1 },
        FightWin::Submission { round: 2 },
        FightWin::Decision { score_diff: 3 },
    ];
    for w in &cases {
        assert_eq!(w.points(), points(w));
    }
}

#[test]
fn fight_win_derives_debug_clone_copy_eq() {
    let w = FightWin::Knockout { round: 1 };
    let w2 = w;
    assert_eq!(w, w2);
    let _ = format!("{w:?}");
}

// ---------------------------------------------------------------------------
// Open-set trait — concrete impls.
// ---------------------------------------------------------------------------

#[test]
fn open_set_impls_agree_with_closed_set() {
    let k = KnockoutWinT { round: 1 };
    let s = SubmissionWinT { round: 2 };
    let d = DecisionWinT { score_diff: 3 };

    assert_eq!(k.points(), points(&FightWin::Knockout { round: 1 }));
    assert_eq!(s.points(), points(&FightWin::Submission { round: 2 }));
    assert_eq!(d.points(), points(&FightWin::Decision { score_diff: 3 }));
}

#[test]
fn points_dyn_matches_static_dispatch() {
    let k = KnockoutWinT { round: 1 };
    assert_eq!(points_dyn(&k), k.points());
    let s = SubmissionWinT { round: 2 };
    assert_eq!(points_dyn(&s), s.points());
    let d = DecisionWinT { score_diff: 3 };
    assert_eq!(points_dyn(&d), d.points());
}

#[test]
fn vec_box_dyn_has_points_compiles() {
    let bag: Vec<Box<dyn HasPoints>> = vec![
        Box::new(KnockoutWinT { round: 1 }),
        Box::new(SubmissionWinT { round: 2 }),
        Box::new(DecisionWinT { score_diff: 3 }),
    ];
    let sum: u32 = bag.iter().map(|w| w.points()).sum();
    assert_eq!(sum, 25 + 16 + 3);
}

#[test]
fn derived_debug_clone_partialeq_for_concrete_wins() {
    let k = KnockoutWinT { round: 1 };
    let kk = k;
    assert_eq!(k, kk);
    let _ = format!("{k:?}");
    let s = SubmissionWinT { round: 1 };
    let _ = format!("{s:?}");
    let d = DecisionWinT { score_diff: 1 };
    let _ = format!("{d:?}");
}

// ---------------------------------------------------------------------------
// Proptest equivalence between ADT and trait approaches.
// ---------------------------------------------------------------------------

proptest! {
    /// For every round in 1..=5 and every score_diff, the closed-set
    /// and open-set forms agree on the points value.
    #[test]
    fn adt_and_trait_agree_on_well_defined_inputs(
        round in 1u32..=5,
        score_diff in 0u32..100,
    ) {
        let k = KnockoutWinT { round };
        let k_adt = FightWin::Knockout { round };
        prop_assert_eq!(k.points(), points(&k_adt));

        let s = SubmissionWinT { round };
        let s_adt = FightWin::Submission { round };
        prop_assert_eq!(s.points(), points(&s_adt));

        let d = DecisionWinT { score_diff };
        let d_adt = FightWin::Decision { score_diff };
        prop_assert_eq!(d.points(), points(&d_adt));
    }
}

#[test]
fn marker_matches_binding_yaml() {
    assert_eq!(
        contract_marker(),
        "contract: oo-object-safety-v1 holds \u{2014} OK"
    );
}
