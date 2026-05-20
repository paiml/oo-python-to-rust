#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
//! M5 capstone demo: refactor a Python Cornerman class hierarchy into
//! Rust trait composition.

use m5_capstone::{contract_marker, FighterCorner, GrapplingCoach, HeadCoach, StrikingCoach};

fn main() {
    println!("M5 \u{00b7} capstone — Cornerman hierarchy ported to Rust traits\n");

    let mut corner = FighterCorner::new();
    corner.add(Box::new(HeadCoach::new("Khabib")));
    corner.add(Box::new(StrikingCoach::new("jab-cross")));
    corner.add(Box::new(GrapplingCoach::new("Sambo")));

    let results = corner.advise_all(3);
    for r in &results {
        match r {
            Ok(line) => println!("ok  {line}"),
            Err(e) => println!("err {e}"),
        }
    }
    assert_eq!(results.len(), 3);
    assert!(results.iter().all(Result::is_ok));

    // Round 0 -> all three impls share the same error class.
    let invalids = corner.advise_all(0);
    assert!(invalids.iter().all(Result::is_err));

    eprintln!("{}", contract_marker());
}
