//! M1 — the four OO pillars retargeted as Rust contract bundles
//! (UFC/BJJ edition).
//!
//! This crate provides one canonical example per pillar, each bound to a
//! YAML contract in `contracts/`:
//!
//! - Encapsulation     → `oo-encapsulation-v1`
//! - Substitutability  → `oo-trait-substitutability-v1`
//! - Composition       → `oo-composition-over-inheritance-v1`
//! - Polymorphism      → `oo-static-dispatch-zero-cost-v1` + `oo-object-safety-v1`
//!
//! Domain: a BJJ belt holds 0–4 stripes; three `Coach` impls motivate a
//! fighter in different styles; a `Promotion` books fights by composing
//! a `FightCard` and `CornerNotes`. proptest + the type system prove the
//! contracts hold.

use std::fmt::Write as _;

// ---------------------------------------------------------------------------
// oo-encapsulation-v1
// ---------------------------------------------------------------------------

/// Errors raised by [`BeltStripes::add_stripe`].
///
/// Bound contract: `oo-encapsulation-v1` (a public method that would
/// otherwise violate the invariant returns an error instead).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BeltError {
    /// `count` is already at `max_stripes`; further stripes would
    /// violate the invariant `count <= max_stripes`. The fighter must
    /// be promoted to the next belt color before more stripes are added.
    BeltFull,
}

impl std::fmt::Display for BeltError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BeltFull => f.write_str("belt is full — promote to next color first"),
        }
    }
}

impl std::error::Error for BeltError {}

/// A BJJ belt's stripe count. `count` is private and the invariant
/// `count <= max_stripes` is preserved by every public method.
///
/// Bound contract: `oo-encapsulation-v1`. The Rust replacement for
/// Python's `_count` convention. `count` is unreachable from outside
/// the module; the only mutation path is [`Self::add_stripe`], which
/// returns a [`BeltError`] rather than silently overshooting the
/// invariant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BeltStripes {
    count: u32,
    max_stripes: u32,
}

impl BeltStripes {
    /// Construct a fresh belt with `count = 0` and the supplied
    /// `max_stripes`. The invariant `count <= max_stripes` holds
    /// trivially after construction.
    #[must_use]
    pub const fn new(max_stripes: u32) -> Self {
        Self {
            count: 0,
            max_stripes,
        }
    }

    /// Construct a belt with the BJJ-standard four-stripe cap.
    #[must_use]
    pub const fn standard() -> Self {
        Self::new(4)
    }

    /// Read the current stripe count. Pure observer.
    #[must_use]
    pub const fn count(&self) -> u32 {
        self.count
    }

    /// Read the configured maximum. Pure observer.
    #[must_use]
    pub const fn max_stripes(&self) -> u32 {
        self.max_stripes
    }

    /// Add one stripe, returning [`BeltError::BeltFull`] if doing so
    /// would violate `count <= max_stripes`.
    ///
    /// # Errors
    /// Returns [`BeltError::BeltFull`] when `count == max_stripes`. The
    /// belt is unchanged in the error case.
    pub fn add_stripe(&mut self) -> Result<(), BeltError> {
        if self.count >= self.max_stripes {
            return Err(BeltError::BeltFull);
        }
        self.count += 1;
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// oo-trait-substitutability-v1 + oo-object-safety-v1
// ---------------------------------------------------------------------------

/// A coach who can motivate a fighter by name.
///
/// Bound contract: `oo-trait-substitutability-v1`. Documented
/// observable property: for every non-empty `fighter`, the returned
/// string is non-empty AND contains `fighter` as a substring.
///
/// Bound contract: `oo-object-safety-v1`. The trait is object-safe:
/// the single method takes `&self`, has no generic type parameters,
/// and does not return `Self`.
pub trait Coach {
    /// Produce a motivational line referencing `fighter`.
    fn motivate(&self, fighter: &str) -> String;
}

/// A no-excuses, fire-breathing head coach.
///
/// Bound contract: `oo-trait-substitutability-v1` (impl).
#[derive(Debug, Default, Clone, Copy)]
pub struct HardcoreCoach;

impl Coach for HardcoreCoach {
    fn motivate(&self, fighter: &str) -> String {
        format!("Get in there {fighter}, no excuses.")
    }
}

/// A laid-back coach who emphasises flow and feel.
///
/// Bound contract: `oo-trait-substitutability-v1` (impl).
#[derive(Debug, Default, Clone, Copy)]
pub struct ChillCoach;

impl Coach for ChillCoach {
    fn motivate(&self, fighter: &str) -> String {
        format!("you got this {fighter}, just flow")
    }
}

/// A tactical coach who calls combinations.
///
/// Bound contract: `oo-trait-substitutability-v1` (impl). The em-dash
/// `—` (U+2014) in the output is deliberate: ruff/RUF001 fires on the
/// visually-similar en-dash, so the output uses the wider em-dash.
#[derive(Debug, Default, Clone, Copy)]
pub struct StrategicCoach;

impl Coach for StrategicCoach {
    fn motivate(&self, fighter: &str) -> String {
        format!("{fighter} \u{2014} work the jab, set up the takedown")
    }
}

/// Static-dispatch motivate — generic, monomorphized at compile time.
///
/// Bound contract: `oo-static-dispatch-zero-cost-v1`. The asm-level
/// "no vtable" check is deferred to the `asm` Makefile target on the
/// host repo. At the source level, this function takes a concrete
/// `&C` and contains a direct (non-indirect) call to `C::motivate`.
pub fn motivate_static<C: Coach>(c: &C, fighter: &str) -> String {
    c.motivate(fighter)
}

/// Dynamic-dispatch motivate — vtable indirection through `&dyn Coach`.
///
/// Bound contract: `oo-static-dispatch-zero-cost-v1` (companion).
/// Exists so [`motivate_static`] and [`motivate_dyn`] are behaviourally
/// equivalent observers: same input, same output, different dispatch
/// strategy.
pub fn motivate_dyn(c: &dyn Coach, fighter: &str) -> String {
    c.motivate(fighter)
}

/// Assemble a fighter's corner: one of each coach style boxed as
/// `Box<dyn Coach>`. Compiles only because [`Coach`] is object-safe.
///
/// Bound contract: `oo-object-safety-v1`. The mere existence of this
/// `Vec<Box<dyn Coach>>` is a compile-time witness that all three
/// proof obligations (receiver-type, no-generic-methods,
/// no-Self-return) are satisfied.
#[must_use]
pub fn assemble_corner() -> Vec<Box<dyn Coach>> {
    vec![
        Box::new(HardcoreCoach),
        Box::new(ChillCoach),
        Box::new(StrategicCoach),
    ]
}

// ---------------------------------------------------------------------------
// oo-composition-over-inheritance-v1
// ---------------------------------------------------------------------------

/// A cornerman's notepad. Holds an in-memory record of every line
/// the corner jots down during a fight or training session.
///
/// Bound contract: `oo-composition-over-inheritance-v1` (the component
/// half of the composition example).
#[derive(Debug, Default, Clone)]
pub struct CornerNotes {
    lines: Vec<String>,
}

impl CornerNotes {
    /// Construct an empty notepad.
    #[must_use]
    pub const fn new() -> Self {
        Self { lines: Vec::new() }
    }

    /// Append `msg` to the notepad.
    pub fn jot(&mut self, msg: &str) {
        self.lines.push(msg.to_owned());
    }

    /// Borrow the underlying note lines for inspection by tests.
    #[must_use]
    pub fn lines(&self) -> &[String] {
        &self.lines
    }
}

/// A booked fight card. Stores `(fighter_a, fighter_b)` tuples in the
/// order they are booked.
///
/// Bound contract: `oo-composition-over-inheritance-v1` (the second
/// component half).
#[derive(Debug, Default, Clone)]
pub struct FightCard {
    fights: Vec<(String, String)>,
}

impl FightCard {
    /// Construct an empty fight card.
    #[must_use]
    pub const fn new() -> Self {
        Self { fights: Vec::new() }
    }

    /// Add a `(fighter_a, fighter_b)` tuple to the card.
    pub fn add(&mut self, fighter_a: &str, fighter_b: &str) {
        self.fights
            .push((fighter_a.to_owned(), fighter_b.to_owned()));
    }

    /// Number of fights currently on the card.
    #[must_use]
    pub fn fight_count(&self) -> usize {
        self.fights.len()
    }

    /// Borrow the underlying fight tuples for inspection by tests.
    #[must_use]
    pub fn fights(&self) -> &[(String, String)] {
        &self.fights
    }
}

/// A promotion (UFC, ONE Championship, …) that *composes* a
/// [`CornerNotes`] and a [`FightCard`] by value rather than inheriting
/// from a parent class.
///
/// Bound contract: `oo-composition-over-inheritance-v1`. The promotion
/// performs work that combines both components — it does not merely
/// forward `FightCard`'s API. The proof obligation "no struct holds a
/// reference to another struct solely to forward methods" is witnessed
/// by [`Self::book_fight`], which mutates both components in a
/// coordinated way and synthesises a notepad line that the
/// [`CornerNotes`] alone could not produce.
#[derive(Debug, Default, Clone)]
pub struct Promotion {
    notes: CornerNotes,
    card: FightCard,
}

impl Promotion {
    /// Construct a fresh promotion with empty components.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            notes: CornerNotes::new(),
            card: FightCard::new(),
        }
    }

    /// Book a fight: add `(fighter_a, fighter_b)` to the card AND
    /// append a `"booked: a vs b"` line to the corner notes.
    ///
    /// # Errors
    /// Cannot fail. Returns `Result` purely to demonstrate idiomatic
    /// Rust error-channel discipline.
    pub fn book_fight(&mut self, fighter_a: &str, fighter_b: &str) -> Result<(), std::fmt::Error> {
        self.card.add(fighter_a, fighter_b);
        let mut line = String::new();
        write!(line, "booked: {fighter_a} vs {fighter_b}")?;
        self.notes.jot(&line);
        Ok(())
    }

    /// Inspect the corner-notes lines (for tests).
    #[must_use]
    pub fn notes_lines(&self) -> &[String] {
        self.notes.lines()
    }

    /// Inspect the card's fight count (for tests).
    #[must_use]
    pub fn card_fight_count(&self) -> usize {
        self.card.fight_count()
    }

    /// Borrow the fight tuples on the card (for tests).
    #[must_use]
    pub fn card_fights(&self) -> &[(String, String)] {
        self.card.fights()
    }
}

// ---------------------------------------------------------------------------
// Runtime marker — printed by the demo binary.
// ---------------------------------------------------------------------------

/// Runtime marker line for the bound contracts of this crate.
///
/// Bound contracts: see crate-level docs. The demo binary asserts the
/// expected behavior of each pillar at runtime and prints this string
/// only if every check passes.
#[must_use]
pub const fn contract_marker() -> &'static str {
    "contract: oo-encapsulation-v1 holds \u{2014} OK"
}
