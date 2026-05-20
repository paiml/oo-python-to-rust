#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
//! M2 demo: exercise Strategy, Decorator, and Adapter.

use m2_classical::{
    contract_marker, rank_with, rank_with_dyn, Coach, EloRanking, Fighter, HardcoreCoach,
    LoggingCoach, Matchmaking, OldSchoolPromoter, PromoterAdapter, WeightClassRanking,
    WinStreakRanking,
};

fn main() {
    println!("M2 \u{00b7} Strategy, Decorator, Adapter\n");

    // Deterministic roster — see CLAUDE prompt for the canonical values.
    let roster = vec![
        Fighter::new("Khabib", 2200, 29, 155),
        Fighter::new("McGregor", 2050, 2, 145),
        Fighter::new("Adesanya", 2150, 6, 185),
    ];

    // Strategy: three impls produce a ranked list each — top fighter
    // varies by criterion.
    let elo_top = rank_with(&EloRanking, roster.clone())[0].name.clone();
    let streak_top = rank_with(&WinStreakRanking, roster.clone())[0].name.clone();
    let weight_top = rank_with(&WeightClassRanking, roster.clone())[0]
        .name
        .clone();
    println!("  strategy   sorted -> [{elo_top}, {streak_top}, {weight_top}]");
    assert_eq!(elo_top, "Khabib");
    assert_eq!(streak_top, "Khabib");
    assert_eq!(weight_top, "McGregor");

    // Strategy via dyn dispatch — same observable behaviour.
    let strategies: [&dyn Matchmaking; 3] = [&EloRanking, &WinStreakRanking, &WeightClassRanking];
    for s in strategies {
        let out = rank_with_dyn(s, roster.clone());
        assert_eq!(out.len(), 3);
    }

    // Decorator: LoggingCoach wraps HardcoreCoach with single delegation.
    let inner = HardcoreCoach;
    let wrapped = LoggingCoach::new(HardcoreCoach);
    let fighter = "Khabib";
    let bare = inner.motivate(fighter);
    let decorated = wrapped.motivate(fighter);
    println!(
        "  decorator  inner={bare:?} wrapped={decorated:?} log={:?}",
        wrapped.log_snapshot()
    );
    assert_eq!(bare, decorated);
    assert_eq!(wrapped.log_snapshot().len(), 1);

    // Adapter: OldSchoolPromoter -> Coach. volume=1 -> 2 `!` (Python parity).
    let adapter = PromoterAdapter::new(OldSchoolPromoter::new(1));
    let line = adapter.motivate("Khabib");
    println!("  adapter    legacy via Coach -> {line:?}");
    assert_eq!(line, "KHABIB!!");

    eprintln!("{}", contract_marker());
}
