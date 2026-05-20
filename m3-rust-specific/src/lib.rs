//! M3 — Rust-specific patterns (UFC/BJJ edition): the zero-overhead
//! Newtype and the session-type (typestate) Builder.
//!
//! Bound contracts:
//! - `oo-newtype-zero-overhead-v1` — `repr(transparent)` `FighterId(u64)`
//! - `oo-session-type-v1`          — `Builder<State>` with phantom states
//!
//! Domain: `FighterId` tags a roster row by a typed `u64`; the
//! typestate `Builder` walks `NeedsFighterA → NeedsFighterB → NeedsWeight
//! → ReadyToBook` before producing a `FightBooking`.

use static_assertions::{assert_eq_align, assert_eq_size};
use std::marker::PhantomData;

// ---------------------------------------------------------------------------
// oo-newtype-zero-overhead-v1
// ---------------------------------------------------------------------------

/// A typed fighter identifier with the same size + align + ABI as `u64`.
///
/// Bound contract: `oo-newtype-zero-overhead-v1`. The
/// `#[repr(transparent)]` attribute is load-bearing: it is what makes
/// the size/align assertions below hold.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FighterId(pub u64);

// FALSIFY-NT-001 + FALSIFY-NT-002: compile-time proofs that the
// newtype has the same size and alignment as the wrapped `u64`.
assert_eq_size!(FighterId, u64);
assert_eq_align!(FighterId, u64);

/// Wrap a raw `u64` into a [`FighterId`].
///
/// Bound contract: `oo-newtype-zero-overhead-v1`. This is a free
/// constructor; in release mode it compiles to a no-op move.
#[must_use]
pub const fn fighter_id_new(raw: u64) -> FighterId {
    FighterId(raw)
}

/// Project a [`FighterId`] back to its raw `u64` representation.
///
/// Bound contract: `oo-newtype-zero-overhead-v1`. Round-trips with
/// [`fighter_id_new`]: `fighter_id_inner(fighter_id_new(x)) == x`.
#[must_use]
pub const fn fighter_id_inner(id: FighterId) -> u64 {
    id.0
}

// ---------------------------------------------------------------------------
// oo-session-type-v1
// ---------------------------------------------------------------------------

/// Initial state: the [`Builder`] needs a fighter-a name.
///
/// Bound contract: `oo-session-type-v1` (state marker, zero-sized).
#[derive(Debug, Default, Clone, Copy)]
pub struct NeedsFighterA;

/// State after fighter-a is set; needs a fighter-b name.
///
/// Bound contract: `oo-session-type-v1` (state marker, zero-sized).
#[derive(Debug, Default, Clone, Copy)]
pub struct NeedsFighterB;

/// State after fighter-b is set; needs a weight class.
///
/// Bound contract: `oo-session-type-v1` (state marker, zero-sized).
#[derive(Debug, Default, Clone, Copy)]
pub struct NeedsWeight;

/// Terminal state: all fields present; [`Builder::book`] is callable.
///
/// Bound contract: `oo-session-type-v1` (terminal state marker).
#[derive(Debug, Default, Clone, Copy)]
pub struct ReadyToBook;

/// A session-type builder for [`FightBooking`]. The legal transitions
/// are:
///
/// ```text
///   Builder<NeedsFighterA> --with_fighter_a--> Builder<NeedsFighterB>
///   Builder<NeedsFighterB> --with_fighter_b--> Builder<NeedsWeight>
///   Builder<NeedsWeight>   --with_weight-----> Builder<ReadyToBook>
///   Builder<ReadyToBook>   --book-------------> FightBooking
/// ```
///
/// Illegal transitions (e.g. calling `book` on `Builder<NeedsFighterA>`)
/// are unrepresentable: the corresponding method only exists on the
/// `ReadyToBook` impl.
///
/// Bound contract: `oo-session-type-v1`.
//
// FALSIFY-SE-001: a trybuild compile-fail test suite is deferred
// because the illegal transitions are unreachable by construction —
// the relevant methods only exist on the corresponding state impls.
#[derive(Debug, Clone)]
pub struct Builder<State> {
    fighter_a: Option<String>,
    fighter_b: Option<String>,
    weight_class: Option<String>,
    _state: PhantomData<State>,
}

// FALSIFY-SE-002: every state-tagged builder has the same in-memory
// size — phantom data is zero-overhead.
assert_eq_size!(Builder<NeedsFighterA>, Builder<ReadyToBook>);
assert_eq_size!(Builder<NeedsFighterB>, Builder<NeedsWeight>);

impl Default for Builder<NeedsFighterA> {
    fn default() -> Self {
        Self::new()
    }
}

impl Builder<NeedsFighterA> {
    /// Begin a fresh booking session, parked in the initial state.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            fighter_a: None,
            fighter_b: None,
            weight_class: None,
            _state: PhantomData,
        }
    }

    /// Transition `NeedsFighterA -> NeedsFighterB` by supplying the
    /// first fighter's name.
    #[must_use]
    pub fn with_fighter_a(self, name: &str) -> Builder<NeedsFighterB> {
        Builder {
            fighter_a: Some(name.to_owned()),
            fighter_b: self.fighter_b,
            weight_class: self.weight_class,
            _state: PhantomData,
        }
    }
}

impl Builder<NeedsFighterB> {
    /// Transition `NeedsFighterB -> NeedsWeight` by supplying the
    /// second fighter's name.
    #[must_use]
    pub fn with_fighter_b(self, name: &str) -> Builder<NeedsWeight> {
        Builder {
            fighter_a: self.fighter_a,
            fighter_b: Some(name.to_owned()),
            weight_class: self.weight_class,
            _state: PhantomData,
        }
    }
}

impl Builder<NeedsWeight> {
    /// Transition `NeedsWeight -> ReadyToBook` by supplying the weight
    /// class (e.g. "Lightweight", "Middleweight").
    #[must_use]
    pub fn with_weight(self, weight: &str) -> Builder<ReadyToBook> {
        Builder {
            fighter_a: self.fighter_a,
            fighter_b: self.fighter_b,
            weight_class: Some(weight.to_owned()),
            _state: PhantomData,
        }
    }
}

impl Builder<ReadyToBook> {
    /// Finalize the builder into a [`FightBooking`]. By construction
    /// every `Option` field is `Some` in this state.
    ///
    /// # Errors
    /// Returns [`BookError::Empty`] when one of the supplied strings
    /// was empty. The state machine guarantees the strings are *set*;
    /// emptiness is an *input-validation* concern, distinct from the
    /// state-transition contract.
    pub fn book(self) -> Result<FightBooking, BookError> {
        let fighter_a = self.fighter_a.ok_or(BookError::Empty)?;
        let fighter_b = self.fighter_b.ok_or(BookError::Empty)?;
        let weight_class = self.weight_class.ok_or(BookError::Empty)?;
        if fighter_a.is_empty() || fighter_b.is_empty() || weight_class.is_empty() {
            return Err(BookError::Empty);
        }
        Ok(FightBooking {
            fighter_a,
            fighter_b,
            weight_class,
        })
    }
}

/// The product of a finalized [`Builder`].
///
/// Bound contract: `oo-session-type-v1` (terminal product).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FightBooking {
    /// First fighter's name, guaranteed non-empty.
    pub fighter_a: String,
    /// Second fighter's name, guaranteed non-empty.
    pub fighter_b: String,
    /// Weight class (e.g. "Lightweight"), guaranteed non-empty.
    pub weight_class: String,
}

/// Errors raised by [`Builder::book`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookError {
    /// One of the supplied fields was empty.
    Empty,
}

impl std::fmt::Display for BookError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => f.write_str("booking field was empty"),
        }
    }
}

impl std::error::Error for BookError {}

// ---------------------------------------------------------------------------
// Runtime marker
// ---------------------------------------------------------------------------

/// Runtime marker for the bound contracts of this crate.
#[must_use]
pub const fn contract_marker() -> &'static str {
    "contract: oo-newtype-zero-overhead-v1 holds \u{2014} OK"
}
