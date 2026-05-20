#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
//! M4 demo: contrast ADT closed-set vs trait open-set on the same
//! fight-win domain.

use m4_adt_vs_traits::{
    contract_marker, points, points_dyn, DecisionWinT, FightWin, HasPoints, KnockoutWinT,
    SubmissionWinT,
};

fn main() {
    println!("M4 \u{00b7} ADT vs trait: the expression problem\n");

    // ADT closed-set side: exhaustive match.
    let wins = [
        FightWin::Knockout { round: 1 },
        FightWin::Submission { round: 2 },
        FightWin::Decision { score_diff: 3 },
    ];
    for w in &wins {
        println!("  adt        {w:?} points={}", points(w));
    }

    // Open-set side: each concrete impls HasPoints.
    let k = KnockoutWinT { round: 1 };
    let s = SubmissionWinT { round: 2 };
    let d = DecisionWinT { score_diff: 3 };
    for w in [&k as &dyn HasPoints, &s, &d] {
        println!("  trait_dyn  points={}", points_dyn(w));
    }

    // Equivalence: both approaches agree.
    assert_eq!(k.points(), points(&FightWin::Knockout { round: 1 }));
    assert_eq!(s.points(), points(&FightWin::Submission { round: 2 }));
    assert_eq!(d.points(), points(&FightWin::Decision { score_diff: 3 }));

    eprintln!("{}", contract_marker());
}
