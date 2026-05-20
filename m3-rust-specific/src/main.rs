#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
//! M3 demo: exercise Newtype + session-type Builder.

use m3_rust_specific::{contract_marker, fighter_id_inner, fighter_id_new, Builder};

fn main() {
    println!("M3 \u{00b7} Newtype + session-type Builder\n");

    // Newtype round-trip.
    let id = fighter_id_new(155);
    println!(
        "  newtype    size_of<FighterId>={} raw={}",
        std::mem::size_of_val(&id),
        fighter_id_inner(id)
    );
    assert_eq!(fighter_id_inner(id), 155);
    assert_eq!(std::mem::size_of_val(&id), std::mem::size_of::<u64>());

    // Session-type Builder happy path.
    let booking = Builder::new()
        .with_fighter_a("Khabib")
        .with_fighter_b("McGregor")
        .with_weight("Lightweight")
        .book()
        .expect("happy-path book always succeeds");
    println!("  session    {booking:?}");
    assert_eq!(booking.fighter_a, "Khabib");
    assert_eq!(booking.fighter_b, "McGregor");
    assert_eq!(booking.weight_class, "Lightweight");

    eprintln!("{}", contract_marker());
}
