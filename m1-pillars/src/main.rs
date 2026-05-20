#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
//! M1 demo: exercise each pillar at runtime and print the contract marker.

use m1_pillars::{
    assemble_corner, contract_marker, motivate_dyn, motivate_static, BeltStripes, ChillCoach,
    HardcoreCoach, Promotion, StrategicCoach,
};

fn main() {
    println!("M1 \u{00b7} the four OO pillars retargeted as contract bundles\n");

    // Encapsulation: invariant holds across a sequence of add_stripe calls.
    let mut belt = BeltStripes::standard();
    while belt.add_stripe().is_ok() {}
    println!(
        "  encapsulation     count={} max={}",
        belt.count(),
        belt.max_stripes()
    );
    assert_eq!(belt.count(), belt.max_stripes());

    // Substitutability: three impls, all non-empty, all contain `fighter`.
    let fighter = "Khabib";
    for line in [
        motivate_static(&HardcoreCoach, fighter),
        motivate_static(&ChillCoach, fighter),
        motivate_static(&StrategicCoach, fighter),
    ] {
        println!("  substitutability  {line}");
        assert!(line.contains(fighter));
    }

    // Polymorphism: same observable output from static + dyn dispatch.
    let c = HardcoreCoach;
    assert_eq!(motivate_static(&c, fighter), motivate_dyn(&c, fighter));

    // Object-safety: Vec<Box<dyn Coach>> compiles + iterates.
    let corner = assemble_corner();
    println!("  object-safety     {} dyn impls", corner.len());
    assert_eq!(corner.len(), 3);

    // Composition: promotion composes CornerNotes + FightCard by value.
    let mut ufc = Promotion::new();
    ufc.book_fight("Khabib", "McGregor").expect("infallible");
    println!(
        "  composition       fights={} notes={}",
        ufc.card_fight_count(),
        ufc.notes_lines().len()
    );

    eprintln!("{}", contract_marker());
}
