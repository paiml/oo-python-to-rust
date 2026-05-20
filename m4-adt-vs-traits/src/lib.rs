//! M4 — the expression problem (UFC/BJJ edition): ADTs as the
//! closed-set alternative to open trait dispatch.
//!
//! This crate intentionally re-binds none of the named contracts in
//! `binding.yaml`; it extends the toolkit by *contrasting* the two
//! approaches. Notes on which contract applies to which approach are
//! in the doc comments below.
//!
//! - The closed-set [`FightWin`] enum + [`points`] function: easy to
//!   add a new *operation* (just write a new free function over
//!   `&FightWin`); adding a new *variant* requires editing the enum +
//!   every exhaustive `match`.
//! - The open-set [`HasPoints`] trait + per-win structs: easy to add a
//!   new *variant* (just `impl HasPoints for NewWin`); adding a new
//!   *operation* requires extending the trait. Object-safety of
//!   [`HasPoints`] is witnessed by [`points_dyn`] (binds
//!   `oo-object-safety-v1` informally).
//!
//! Domain: three ways a fight can be won — Knockout (round-bonus),
//! Submission (round-bonus), Decision (judges' score spread). Each
//! variant has its own point formula.

// ---------------------------------------------------------------------------
// Closed-set ADT — FightWin
// ---------------------------------------------------------------------------

/// A fight-ending outcome, modelled as a closed-set algebraic data type.
///
/// Adding a new variant here is an *exhaustive* change: every `match`
/// over `FightWin` will fail to compile until the new arm is handled.
/// That is the ADT's superpower (compiler-checked completeness) and
/// its weakness (every consumer must be edited).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FightWin {
    /// A knockout victory in `round`. `points` = `(6 - round) * 5`,
    /// so an early KO is worth more.
    Knockout {
        /// Round the knockout occurred in (typically 1..=5).
        round: u32,
    },
    /// A submission victory in `round`. `points` = `(6 - round) * 4`.
    Submission {
        /// Round the submission occurred in (typically 1..=5).
        round: u32,
    },
    /// A decision victory. `points` = `score_diff` (judges' spread).
    Decision {
        /// Judges' score spread; treated as raw points.
        score_diff: u32,
    },
}

impl FightWin {
    /// Method-form points calculation — convenient for chained calls.
    #[must_use]
    pub const fn points(&self) -> u32 {
        match *self {
            Self::Knockout { round } => (6 - round) * 5,
            Self::Submission { round } => (6 - round) * 4,
            Self::Decision { score_diff } => score_diff,
        }
    }
}

/// Free-function form: points for a [`FightWin`], computed by
/// exhaustive match.
#[must_use]
pub const fn points(w: &FightWin) -> u32 {
    match *w {
        FightWin::Knockout { round } => (6 - round) * 5,
        FightWin::Submission { round } => (6 - round) * 4,
        FightWin::Decision { score_diff } => score_diff,
    }
}

// ---------------------------------------------------------------------------
// Open-set trait — HasPoints
// ---------------------------------------------------------------------------

/// Open-set alternative to [`FightWin`]. Anyone in any crate can `impl
/// HasPoints for MyWin` without editing the enum.
///
/// Bound contract: `oo-object-safety-v1`. The single method takes
/// `&self`, has no generic parameters, and does not return `Self`.
pub trait HasPoints {
    /// Compute the points for `self`.
    fn points(&self) -> u32;
}

/// Concrete knockout type for the open-set side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KnockoutWinT {
    /// Round the knockout occurred in.
    pub round: u32,
}

/// Concrete submission type for the open-set side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubmissionWinT {
    /// Round the submission occurred in.
    pub round: u32,
}

/// Concrete decision type for the open-set side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecisionWinT {
    /// Judges' score spread; raw points.
    pub score_diff: u32,
}

impl HasPoints for KnockoutWinT {
    fn points(&self) -> u32 {
        (6 - self.round) * 5
    }
}

impl HasPoints for SubmissionWinT {
    fn points(&self) -> u32 {
        (6 - self.round) * 4
    }
}

impl HasPoints for DecisionWinT {
    fn points(&self) -> u32 {
        self.score_diff
    }
}

/// Dyn-dispatch site for the open-set [`HasPoints`] trait.
///
/// Bound contract: `oo-object-safety-v1`. Existence of this function —
/// and its use in tests with `&dyn HasPoints` references — is a
/// compile-time witness that `HasPoints` is object-safe.
#[must_use]
pub fn points_dyn(w: &dyn HasPoints) -> u32 {
    w.points()
}

// ---------------------------------------------------------------------------
// Runtime marker
// ---------------------------------------------------------------------------

/// Runtime marker for the bound contracts of this crate.
#[must_use]
pub const fn contract_marker() -> &'static str {
    "contract: oo-object-safety-v1 holds \u{2014} OK"
}
