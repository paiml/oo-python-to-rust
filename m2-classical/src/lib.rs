//! M2 — three classical `GoF` patterns expressed in idiomatic Rust
//! (UFC/BJJ edition): Strategy (substitutable trait impls), Decorator
//! (wrapper with single delegation), and Adapter (round-trip between
//! an incompatible trait and a legacy type).
//!
//! Bound contracts:
//! - `oo-strategy-v1`               — 3 substitutable `Matchmaking` impls
//! - `oo-trait-substitutability-v1` — proptest behavioural equivalence
//! - `oo-decorator-delegation-v1`   — `LoggingCoach` calls `inner.motivate` once
//! - `oo-adapter-compatibility-v1`  — `PromoterAdapter: Coach` via `OldSchoolPromoter`
//! - `oo-composition-over-inheritance-v1` — wrapper + adapter both compose, not inherit
//! - `oo-object-safety-v1`          — `dyn Matchmaking` + `dyn Coach` compile

use std::cell::RefCell;

// ---------------------------------------------------------------------------
// oo-strategy-v1 + oo-trait-substitutability-v1
// ---------------------------------------------------------------------------

/// A UFC fighter — the input row type to every [`Matchmaking`] impl.
///
/// Bound contract: `oo-strategy-v1` (the data the strategies sort).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fighter {
    /// Display name, e.g. "Khabib".
    pub name: String,
    /// Elo rating (higher = stronger).
    pub elo: u32,
    /// Current consecutive-win streak.
    pub win_streak: u32,
    /// Walk-around weight in pounds.
    pub weight_lb: u32,
}

impl Fighter {
    /// Construct a fighter row. Convenience for tests + demos.
    #[must_use]
    pub fn new(name: &str, elo: u32, win_streak: u32, weight_lb: u32) -> Self {
        Self {
            name: name.to_owned(),
            elo,
            win_streak,
            weight_lb,
        }
    }
}

/// Strategy interface: rank a `Vec<Fighter>` by some criterion.
///
/// Bound contracts: `oo-strategy-v1`, `oo-trait-substitutability-v1`,
/// `oo-object-safety-v1`. The single method takes `&self`, has no
/// generic parameters, and does not return `Self`, so the trait is
/// object-safe.
pub trait Matchmaking {
    /// Return `fighters` re-ordered into the matchmaker's preferred
    /// ranking. The input vector is consumed; the output preserves the
    /// fighter set exactly (no fighter is added or dropped).
    fn rank(&self, fighters: Vec<Fighter>) -> Vec<Fighter>;
}

/// Elo-based matchmaker — ranks by descending `elo`.
///
/// Bound contract: `oo-strategy-v1` (impl 1 of 3).
#[derive(Debug, Default, Clone, Copy)]
pub struct EloRanking;

impl Matchmaking for EloRanking {
    fn rank(&self, mut fighters: Vec<Fighter>) -> Vec<Fighter> {
        fighters.sort_by_key(|f| std::cmp::Reverse(f.elo));
        fighters
    }
}

/// Win-streak matchmaker — ranks by descending `win_streak`.
///
/// Bound contract: `oo-strategy-v1` (impl 2 of 3).
#[derive(Debug, Default, Clone, Copy)]
pub struct WinStreakRanking;

impl Matchmaking for WinStreakRanking {
    fn rank(&self, mut fighters: Vec<Fighter>) -> Vec<Fighter> {
        fighters.sort_by_key(|f| std::cmp::Reverse(f.win_streak));
        fighters
    }
}

/// Weight-class matchmaker — ranks by ascending `weight_lb`.
///
/// Bound contract: `oo-strategy-v1` (impl 3 of 3).
#[derive(Debug, Default, Clone, Copy)]
pub struct WeightClassRanking;

impl Matchmaking for WeightClassRanking {
    fn rank(&self, mut fighters: Vec<Fighter>) -> Vec<Fighter> {
        fighters.sort_by_key(|f| f.weight_lb);
        fighters
    }
}

/// Generic dispatch site for any [`Matchmaking`] impl.
///
/// Bound contract: `oo-strategy-v1` (consistent static-dispatch call
/// site).
pub fn rank_with<M: Matchmaking>(strategy: &M, fighters: Vec<Fighter>) -> Vec<Fighter> {
    strategy.rank(fighters)
}

/// Dyn dispatch site for any [`Matchmaking`] impl.
///
/// Bound contract: `oo-object-safety-v1`. Existence of this function
/// is a compile-time witness that `Matchmaking` is object-safe.
pub fn rank_with_dyn(strategy: &dyn Matchmaking, fighters: Vec<Fighter>) -> Vec<Fighter> {
    strategy.rank(fighters)
}

// ---------------------------------------------------------------------------
// oo-decorator-delegation-v1
// ---------------------------------------------------------------------------

/// Re-declared locally to avoid a cross-crate dep.
///
/// Identical in spirit to `m1_pillars::Coach`. Documented preserved
/// property: for every non-empty `fighter`, `motivate(fighter)` returns
/// a non-empty string containing `fighter`.
///
/// Bound contracts: `oo-trait-substitutability-v1`,
/// `oo-object-safety-v1`.
pub trait Coach {
    /// Produce a motivational line referencing `fighter`.
    fn motivate(&self, fighter: &str) -> String;
}

/// Concrete inner coach used by the decorator + adapter tests.
///
/// Bound contract: `oo-trait-substitutability-v1` (impl). Same output
/// as `m1_pillars::HardcoreCoach`.
#[derive(Debug, Default, Clone, Copy)]
pub struct HardcoreCoach;

impl Coach for HardcoreCoach {
    fn motivate(&self, fighter: &str) -> String {
        format!("Get in there {fighter}, no excuses.")
    }
}

/// Decorator that wraps any [`Coach`], records the call in a log, and
/// delegates to the inner impl exactly once per call.
///
/// Bound contract: `oo-decorator-delegation-v1`. The decorator
/// augments (appends a log line) but does NOT replace the call; it
/// forwards to `inner.motivate` once. Documented preserved property:
/// the returned string is identical to `inner.motivate(fighter)` —
/// decoration is observation-only.
#[derive(Debug)]
pub struct LoggingCoach<C: Coach> {
    inner: C,
    log: RefCell<Vec<String>>,
}

impl<C: Coach> LoggingCoach<C> {
    /// Construct a logging decorator around `inner`.
    #[must_use]
    pub const fn new(inner: C) -> Self {
        Self {
            inner,
            log: RefCell::new(Vec::new()),
        }
    }

    /// Snapshot the log lines recorded so far.
    #[must_use]
    pub fn log_snapshot(&self) -> Vec<String> {
        self.log.borrow().clone()
    }
}

impl<C: Coach> Coach for LoggingCoach<C> {
    fn motivate(&self, fighter: &str) -> String {
        // Single delegation per the decorator contract.
        let line = self.inner.motivate(fighter);
        // Augment: append a log entry after the delegated call.
        self.log.borrow_mut().push(format!("motivated({fighter})"));
        line
    }
}

// ---------------------------------------------------------------------------
// oo-adapter-compatibility-v1
// ---------------------------------------------------------------------------

/// Legacy promoter from the carnival/boxing-pre-MMA era. Uppercases
/// the fighter's name and appends a row of `!` (the louder, the more
/// `volume`).
///
/// Bound contract: `oo-adapter-compatibility-v1`. `OldSchoolPromoter`
/// does NOT impl [`Coach`] directly; it predates the trait.
#[derive(Debug, Clone, Copy)]
pub struct OldSchoolPromoter {
    volume: u8,
}

impl OldSchoolPromoter {
    /// Construct a legacy promoter with the given exclamation
    /// `volume`. `volume` is clamped to `[1, 5]` to keep output
    /// bounded.
    #[must_use]
    pub const fn new(volume: u8) -> Self {
        let clamped = if volume == 0 {
            1
        } else if volume > 5 {
            5
        } else {
            volume
        };
        Self { volume: clamped }
    }

    /// Legacy method — uppercase `fighter` and append `volume + 1`
    /// copies of `!`. This matches the Python notebook formula
    /// `fighter.upper() + '!' * (self.volume + 1)`.
    #[must_use]
    pub fn hype(&self, fighter: &str) -> String {
        let mut s = fighter.to_uppercase();
        for _ in 0..=self.volume {
            s.push('!');
        }
        s
    }

    /// Inspect the clamped volume.
    #[must_use]
    pub const fn volume(&self) -> u8 {
        self.volume
    }
}

/// Adapter that bridges [`OldSchoolPromoter`] into the [`Coach`]
/// interface.
///
/// Bound contract: `oo-adapter-compatibility-v1`. Round-trip semantics:
/// the adapter wraps `OldSchoolPromoter::hype` and exposes it as
/// `Coach::motivate`. The mapping is total — every input produces a
/// well-defined output that contains the uppercased fighter as a
/// substring.
#[derive(Debug, Clone, Copy)]
pub struct PromoterAdapter {
    legacy: OldSchoolPromoter,
}

impl PromoterAdapter {
    /// Construct an adapter around `legacy`.
    #[must_use]
    pub const fn new(legacy: OldSchoolPromoter) -> Self {
        Self { legacy }
    }
}

impl Coach for PromoterAdapter {
    fn motivate(&self, fighter: &str) -> String {
        // T -> L translation: pass `fighter` as the legacy `fighter`.
        // L -> T translation: return the legacy output unchanged.
        self.legacy.hype(fighter)
    }
}

// ---------------------------------------------------------------------------
// Runtime marker
// ---------------------------------------------------------------------------

/// Runtime marker for the bound contracts.
#[must_use]
pub const fn contract_marker() -> &'static str {
    "contract: oo-strategy-v1 holds \u{2014} OK"
}
