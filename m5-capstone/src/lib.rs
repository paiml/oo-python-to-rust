//! M5 — capstone (UFC/BJJ edition): refactor a Python class hierarchy
//! into a Rust trait composition.
//!
//! Bound contracts (re-binds): `oo-strategy-v1`,
//! `oo-trait-substitutability-v1`, `oo-object-safety-v1`.
//!
//! # The Python original
//!
//! ```python
//! class Cornerman(ABC):
//!     @abstractmethod
//!     def advise(self, round_: int) -> str: ...
//!
//! class HeadCoach(Cornerman):
//!     def __init__(self, fighter: str): self.fighter = fighter
//!     def advise(self, round_): return f'head[{self.fighter}] R{round_}: ...'
//!
//! class StrikingCoach(Cornerman):
//!     def __init__(self, focus: str): self.focus = focus
//!     def advise(self, round_): return f'striking[{self.focus}] R{round_}: ...'
//!
//! class GrapplingCoach(Cornerman):
//!     def __init__(self, style: str): self.style = style
//!     def advise(self, round_): return f'grappling[{self.style}] R{round_}: ...'
//!
//! class FighterCorner:
//!     def __init__(self): self.cornermen = []
//!     def add(self, c): self.cornermen.append(c)
//!     def advise_all(self, round_):
//!         return [c.advise(round_) for c in self.cornermen]
//! ```
//!
//! The Python design uses inheritance for code reuse it does not
//! actually need — each subclass overrides every method. The Rust
//! port replaces the `Cornerman` base class with a *trait* (no shared
//! state to inherit) and assembles `FighterCorner` by composition
//! (`Vec<Box<dyn Cornerman>>`), per `oo-object-safety-v1`.

// ---------------------------------------------------------------------------
// Errors
// ---------------------------------------------------------------------------

/// Errors that any [`Cornerman`] impl may return.
///
/// Bound contract: `oo-trait-substitutability-v1`. All impls share
/// this error class, so substitutability holds at the type level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CornermanError {
    /// The cornerman was asked to advise about round `0`, which is
    /// outside the fight envelope (rounds are 1-indexed).
    InvalidRound,
}

impl std::fmt::Display for CornermanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidRound => f.write_str("invalid round"),
        }
    }
}

impl std::error::Error for CornermanError {}

// ---------------------------------------------------------------------------
// The trait
// ---------------------------------------------------------------------------

/// A cornerman who can deliver round-specific advice.
///
/// Bound contract: `oo-trait-substitutability-v1`,
/// `oo-object-safety-v1`. Documented observable property: on any
/// `round >= 1`, the returned `Ok(String)` is non-empty AND contains
/// `R<round>` as a substring. On `round == 0`, all impls return
/// `Err(CornermanError::InvalidRound)`.
pub trait Cornerman {
    /// Deliver round-specific advice.
    ///
    /// # Errors
    /// Returns [`CornermanError::InvalidRound`] when `round == 0`. All
    /// concrete impls share this error class — that is what makes
    /// them Liskov-substitutable.
    fn advise(&self, round: u32) -> Result<String, CornermanError>;
}

// ---------------------------------------------------------------------------
// Three concrete impls.
// ---------------------------------------------------------------------------

/// Head coach — advises the fighter by name.
///
/// Bound contract: `oo-strategy-v1` (impl 1 of 3).
#[derive(Debug, Clone)]
pub struct HeadCoach {
    fighter: String,
}

impl HeadCoach {
    /// Construct a head coach bound to `fighter`.
    #[must_use]
    pub fn new(fighter: &str) -> Self {
        Self {
            fighter: fighter.to_owned(),
        }
    }
}

impl Cornerman for HeadCoach {
    fn advise(&self, round: u32) -> Result<String, CornermanError> {
        if round == 0 {
            return Err(CornermanError::InvalidRound);
        }
        Ok(format!(
            "head[{}] R{round}: control the cage, breathe.",
            self.fighter
        ))
    }
}

/// Striking coach — advises based on a striking focus.
///
/// Bound contract: `oo-strategy-v1` (impl 2 of 3).
#[derive(Debug, Clone)]
pub struct StrikingCoach {
    focus: String,
}

impl StrikingCoach {
    /// Construct a striking coach with the given `focus` (e.g.
    /// "jab-cross", "low-kicks").
    #[must_use]
    pub fn new(focus: &str) -> Self {
        Self {
            focus: focus.to_owned(),
        }
    }
}

impl Cornerman for StrikingCoach {
    fn advise(&self, round: u32) -> Result<String, CornermanError> {
        if round == 0 {
            return Err(CornermanError::InvalidRound);
        }
        Ok(format!(
            "striking[{}] R{round}: jab high, kick low.",
            self.focus
        ))
    }
}

/// Grappling coach — advises based on a grappling style.
///
/// Bound contract: `oo-strategy-v1` (impl 3 of 3).
#[derive(Debug, Clone)]
pub struct GrapplingCoach {
    style: String,
}

impl GrapplingCoach {
    /// Construct a grappling coach with the given `style` (e.g.
    /// "Sambo", "BJJ", "Wrestling").
    #[must_use]
    pub fn new(style: &str) -> Self {
        Self {
            style: style.to_owned(),
        }
    }
}

impl Cornerman for GrapplingCoach {
    fn advise(&self, round: u32) -> Result<String, CornermanError> {
        if round == 0 {
            return Err(CornermanError::InvalidRound);
        }
        Ok(format!(
            "grappling[{}] R{round}: posture in guard, hunt the back.",
            self.style
        ))
    }
}

// ---------------------------------------------------------------------------
// Composition: FighterCorner holds Vec<Box<dyn Cornerman>>.
// ---------------------------------------------------------------------------

/// Composition root — holds a heterogeneous bag of cornermen and
/// broadcasts advice to all of them for a given round.
///
/// Bound contract: `oo-object-safety-v1`. The
/// `Vec<Box<dyn Cornerman>>` only typechecks because `Cornerman` is
/// object-safe.
#[derive(Default)]
pub struct FighterCorner {
    cornermen: Vec<Box<dyn Cornerman>>,
}

impl std::fmt::Debug for FighterCorner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FighterCorner")
            .field("cornerman_count", &self.cornermen.len())
            .finish()
    }
}

impl FighterCorner {
    /// Construct an empty corner.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            cornermen: Vec::new(),
        }
    }

    /// Append `cornerman`. Takes a `Box<dyn Cornerman>` to make the
    /// heterogeneous nature of the bag explicit at the call site.
    pub fn add(&mut self, cornerman: Box<dyn Cornerman>) {
        self.cornermen.push(cornerman);
    }

    /// Number of cornermen currently registered.
    #[must_use]
    pub fn len(&self) -> usize {
        self.cornermen.len()
    }

    /// Whether the corner has zero cornermen.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.cornermen.is_empty()
    }

    /// Ask every cornerman in registration order to advise on `round`.
    /// Returns one result per cornerman.
    ///
    /// Bound contract: `oo-trait-substitutability-v1`,
    /// `oo-object-safety-v1`. The method relies on every impl honouring
    /// the trait's documented behaviour.
    #[must_use]
    pub fn advise_all(&self, round: u32) -> Vec<Result<String, CornermanError>> {
        self.cornermen.iter().map(|c| c.advise(round)).collect()
    }
}

// ---------------------------------------------------------------------------
// Runtime marker
// ---------------------------------------------------------------------------

/// Runtime marker for the bound contracts of this crate.
#[must_use]
pub const fn contract_marker() -> &'static str {
    "contract: oo-trait-substitutability-v1 holds \u{2014} OK"
}
