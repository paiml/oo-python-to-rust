#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
//! Behavioural + structural tests for the m1-pillars contracts.

use m1_pillars::{
    assemble_corner, contract_marker, motivate_dyn, motivate_static, BeltError, BeltStripes,
    ChillCoach, Coach, CornerNotes, FightCard, HardcoreCoach, Promotion, StrategicCoach,
};
use proptest::prelude::*;

// ---------------------------------------------------------------------------
// oo-encapsulation-v1
// ---------------------------------------------------------------------------

#[test]
fn belt_starts_at_zero_with_supplied_max() {
    let b = BeltStripes::new(5);
    assert_eq!(b.count(), 0);
    assert_eq!(b.max_stripes(), 5);
}

#[test]
fn belt_standard_has_four_stripe_cap() {
    let b = BeltStripes::standard();
    assert_eq!(b.count(), 0);
    assert_eq!(b.max_stripes(), 4);
}

#[test]
fn belt_at_zero_max_immediately_rejects_add_stripe() {
    let mut b = BeltStripes::new(0);
    assert_eq!(b.add_stripe(), Err(BeltError::BeltFull));
    assert_eq!(b.count(), 0);
}

#[test]
fn belt_add_stripe_progresses_until_max_then_errors() {
    let mut b = BeltStripes::standard();
    assert!(b.add_stripe().is_ok());
    assert!(b.add_stripe().is_ok());
    assert!(b.add_stripe().is_ok());
    assert!(b.add_stripe().is_ok());
    assert_eq!(b.add_stripe(), Err(BeltError::BeltFull));
    assert_eq!(b.count(), 4);
}

#[test]
fn belt_error_renders_human_message() {
    // Exercise Display + Debug + Error trait impls for full coverage.
    let e = BeltError::BeltFull;
    assert_eq!(
        format!("{e}"),
        "belt is full \u{2014} promote to next color first"
    );
    let _ = format!("{e:?}");
    let as_err: &dyn std::error::Error = &e;
    assert!(as_err.source().is_none());
}

proptest! {
    /// FALSIFY-EN-002: proptest random method sequences must keep the
    /// invariant `count <= max_stripes` true after every call.
    #[test]
    fn belt_invariant_holds_under_random_sequences(
        max in 0u32..256,
        steps in 0usize..512,
    ) {
        let mut b = BeltStripes::new(max);
        for _ in 0..steps {
            let _ = b.add_stripe();
            prop_assert!(b.count() <= b.max_stripes());
        }
        // Eventually saturates at max.
        prop_assert!(b.count() <= max);
    }
}

// ---------------------------------------------------------------------------
// oo-trait-substitutability-v1
// ---------------------------------------------------------------------------

#[test]
fn hardcore_coach_output_matches_python() {
    assert_eq!(
        HardcoreCoach.motivate("Khabib"),
        "Get in there Khabib, no excuses."
    );
}

#[test]
fn chill_coach_output_matches_python() {
    assert_eq!(
        ChillCoach.motivate("Khabib"),
        "you got this Khabib, just flow"
    );
}

#[test]
fn strategic_coach_uses_em_dash_separator() {
    // EM DASH (U+2014) deliberate — ruff/RUF001 fires on en-dash.
    let out = StrategicCoach.motivate("Khabib");
    assert_eq!(out, "Khabib \u{2014} work the jab, set up the takedown");
    assert!(out.contains('\u{2014}'));
    assert!(!out.contains('\u{2013}'));
}

proptest! {
    /// FALSIFY-TS-001: all 3 impls produce non-empty strings containing
    /// the input fighter (the documented observable property).
    #[test]
    fn all_coaches_produce_non_empty_strings_containing_fighter(
        fighter in "[A-Za-z]{1,16}",
    ) {
        for line in [
            HardcoreCoach.motivate(&fighter),
            ChillCoach.motivate(&fighter),
            StrategicCoach.motivate(&fighter),
        ] {
            prop_assert!(!line.is_empty());
            prop_assert!(line.contains(&fighter));
        }
    }
}

// ---------------------------------------------------------------------------
// oo-static-dispatch-zero-cost-v1 (behavioural equivalence)
// ---------------------------------------------------------------------------

proptest! {
    /// Static and dynamic dispatch produce the same observable output
    /// across all 3 impls. The asm-diff for true zero-cost is deferred
    /// to the `cargo asm` Makefile target.
    #[test]
    fn static_and_dyn_dispatch_observable_equal(fighter in "[A-Za-z]{1,16}") {
        let h = HardcoreCoach;
        let c = ChillCoach;
        let s = StrategicCoach;
        prop_assert_eq!(motivate_static(&h, &fighter), motivate_dyn(&h, &fighter));
        prop_assert_eq!(motivate_static(&c, &fighter), motivate_dyn(&c, &fighter));
        prop_assert_eq!(motivate_static(&s, &fighter), motivate_dyn(&s, &fighter));
    }
}

// ---------------------------------------------------------------------------
// oo-object-safety-v1
// ---------------------------------------------------------------------------

#[test]
fn vec_box_dyn_coach_compiles_and_produces_three_distinct_lines() {
    let corner = assemble_corner();
    assert_eq!(corner.len(), 3);
    let lines: Vec<String> = corner.iter().map(|c| c.motivate("Khabib")).collect();
    // All three lines distinct — confirms the vtable dispatched to
    // three different impls, not the same one three times.
    assert_ne!(lines[0], lines[1]);
    assert_ne!(lines[1], lines[2]);
    assert_ne!(lines[0], lines[2]);
}

// ---------------------------------------------------------------------------
// oo-composition-over-inheritance-v1
// ---------------------------------------------------------------------------

#[test]
fn promotion_default_constructs_empty_components() {
    let p = Promotion::default();
    assert_eq!(p.card_fight_count(), 0);
    assert!(p.notes_lines().is_empty());
}

#[test]
fn promotion_new_constructs_empty_components() {
    let p = Promotion::new();
    assert_eq!(p.card_fight_count(), 0);
    assert!(p.notes_lines().is_empty());
}

#[test]
fn promotion_book_fight_composes_card_and_notes() {
    let mut p = Promotion::new();
    p.book_fight("Khabib", "McGregor").expect("infallible");
    p.book_fight("Adesanya", "Pereira").expect("infallible");

    assert_eq!(p.card_fight_count(), 2);
    assert_eq!(p.notes_lines().len(), 2);

    // The notes line includes both fighters — proof the promotion does
    // NOT merely forward `CornerNotes::jot`; it synthesises a new datum
    // from BOTH components.
    assert_eq!(p.notes_lines()[0], "booked: Khabib vs McGregor");
    assert_eq!(p.notes_lines()[1], "booked: Adesanya vs Pereira");

    assert_eq!(
        p.card_fights()[0],
        ("Khabib".to_owned(), "McGregor".to_owned())
    );
    assert_eq!(
        p.card_fights()[1],
        ("Adesanya".to_owned(), "Pereira".to_owned())
    );
}

#[test]
fn corner_notes_default_and_new_are_equivalent() {
    let a = CornerNotes::default();
    let b = CornerNotes::new();
    assert!(a.lines().is_empty());
    assert!(b.lines().is_empty());
}

#[test]
fn corner_notes_record_lines_in_order() {
    let mut n = CornerNotes::new();
    n.jot("first");
    n.jot("second");
    assert_eq!(n.lines(), &["first".to_owned(), "second".to_owned()]);
}

#[test]
fn fight_card_default_and_new_are_equivalent() {
    let a = FightCard::default();
    let b = FightCard::new();
    assert_eq!(a.fight_count(), 0);
    assert_eq!(b.fight_count(), 0);
}

#[test]
fn fight_card_add_increments_fight_count() {
    let mut c = FightCard::new();
    c.add("Khabib", "McGregor");
    c.add("Adesanya", "Pereira");
    assert_eq!(c.fight_count(), 2);
    assert_eq!(c.fights()[0], ("Khabib".to_owned(), "McGregor".to_owned()));
}

// ---------------------------------------------------------------------------
// Runtime marker
// ---------------------------------------------------------------------------

#[test]
fn marker_matches_binding_yaml() {
    assert_eq!(
        contract_marker(),
        "contract: oo-encapsulation-v1 holds \u{2014} OK"
    );
}
