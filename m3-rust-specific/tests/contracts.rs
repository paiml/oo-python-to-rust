#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
//! Behavioural + layout tests for the m3-rust-specific contracts.

use m3_rust_specific::{
    contract_marker, fighter_id_inner, fighter_id_new, BookError, Builder, FightBooking, FighterId,
    NeedsFighterA, NeedsFighterB, NeedsWeight, ReadyToBook,
};
use proptest::prelude::*;
use std::mem::{align_of, size_of};

// ---------------------------------------------------------------------------
// oo-newtype-zero-overhead-v1
// ---------------------------------------------------------------------------

#[test]
fn fighter_id_has_same_size_as_u64() {
    assert_eq!(size_of::<FighterId>(), size_of::<u64>());
}

#[test]
fn fighter_id_has_same_align_as_u64() {
    assert_eq!(align_of::<FighterId>(), align_of::<u64>());
}

proptest! {
    /// Newtype round-trip on random `u64` inputs.
    #[test]
    fn fighter_id_round_trip(raw: u64) {
        let id = fighter_id_new(raw);
        prop_assert_eq!(fighter_id_inner(id), raw);
    }
}

#[test]
fn fighter_id_supports_derived_traits() {
    let a = fighter_id_new(7);
    let b = fighter_id_new(7);
    let c = fighter_id_new(8);
    assert_eq!(a, b);
    assert_ne!(a, c);
    let _ = format!("{a:?}");
}

// ---------------------------------------------------------------------------
// oo-session-type-v1
// ---------------------------------------------------------------------------

#[test]
fn builder_happy_path_constructs_booking() {
    let m: FightBooking = Builder::new()
        .with_fighter_a("Khabib")
        .with_fighter_b("McGregor")
        .with_weight("Lightweight")
        .book()
        .expect("happy path");
    assert_eq!(m.fighter_a, "Khabib");
    assert_eq!(m.fighter_b, "McGregor");
    assert_eq!(m.weight_class, "Lightweight");
}

#[test]
fn builder_default_starts_at_needs_fighter_a() {
    let b: Builder<NeedsFighterA> = Builder::default();
    let m = b
        .with_fighter_a("a")
        .with_fighter_b("b")
        .with_weight("c")
        .book()
        .expect("happy");
    assert_eq!(m.fighter_a, "a");
}

#[test]
fn book_returns_empty_error_for_empty_fighter_a() {
    let r = Builder::new()
        .with_fighter_a("")
        .with_fighter_b("b")
        .with_weight("c")
        .book();
    assert_eq!(r, Err(BookError::Empty));
}

#[test]
fn book_returns_empty_error_for_empty_fighter_b() {
    let r = Builder::new()
        .with_fighter_a("a")
        .with_fighter_b("")
        .with_weight("c")
        .book();
    assert_eq!(r, Err(BookError::Empty));
}

#[test]
fn book_returns_empty_error_for_empty_weight() {
    let r = Builder::new()
        .with_fighter_a("a")
        .with_fighter_b("b")
        .with_weight("")
        .book();
    assert_eq!(r, Err(BookError::Empty));
}

#[test]
fn book_error_renders_human_message() {
    let e = BookError::Empty;
    assert_eq!(format!("{e}"), "booking field was empty");
    let _ = format!("{e:?}");
    let as_err: &dyn std::error::Error = &e;
    assert!(as_err.source().is_none());
}

#[test]
fn phantom_states_are_zero_sized() {
    assert_eq!(size_of::<NeedsFighterA>(), 0);
    assert_eq!(size_of::<NeedsFighterB>(), 0);
    assert_eq!(size_of::<NeedsWeight>(), 0);
    assert_eq!(size_of::<ReadyToBook>(), 0);
}

#[test]
fn builder_size_invariant_across_states() {
    // Phantom data does not change the in-memory size.
    assert_eq!(
        size_of::<Builder<NeedsFighterA>>(),
        size_of::<Builder<ReadyToBook>>()
    );
    assert_eq!(
        size_of::<Builder<NeedsFighterB>>(),
        size_of::<Builder<NeedsWeight>>()
    );
}

proptest! {
    /// Happy-path booking succeeds for any non-empty triple.
    #[test]
    fn book_succeeds_for_any_non_empty_triple(
        fighter_a in "[A-Za-z]{1,32}",
        fighter_b in "[A-Za-z]{1,32}",
        weight in "[A-Za-z ]{1,32}",
    ) {
        let r = Builder::new()
            .with_fighter_a(&fighter_a)
            .with_fighter_b(&fighter_b)
            .with_weight(&weight)
            .book();
        prop_assert!(r.is_ok());
    }
}

#[test]
fn marker_matches_binding_yaml() {
    assert_eq!(
        contract_marker(),
        "contract: oo-newtype-zero-overhead-v1 holds \u{2014} OK"
    );
}
