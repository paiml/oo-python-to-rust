"""Author the 5 companion notebooks for oo-python-to-rust.

Each notebook is testable top-to-bottom — every code cell ends in ``assert``
statements that fail loudly if the contract is violated. Domain is UFC + BJJ
throughout (Coaches motivate fighters, Cornermen advise per round, FightBooking
builder, FightWin sum-type, etc.) — matches the noahgift functional-intro
tutorial style.
"""

from pathlib import Path
from textwrap import dedent

import nbformat as nbf

REPO = 'paiml/oo-python-to-rust'
COLAB_URL = 'https://colab.research.google.com/github/{repo}/blob/main/notebooks/{name}.ipynb'
BADGE_URL = 'https://colab.research.google.com/assets/colab-badge.svg'


def badge(name: str) -> str:
    return f'[![Open In Colab]({BADGE_URL})]({COLAB_URL.format(repo=REPO, name=name)})'


def code(body: str) -> tuple[str, str]:
    return ('code', dedent(body).strip('\n'))


def md(body: str) -> tuple[str, str]:
    return ('md', dedent(body).strip('\n'))


def nb(
    title: str,
    name: str,
    intro: str,
    cells: list[tuple[str, str]],
    rust_pointer: str,
) -> nbf.NotebookNode:
    """Build a notebook from (kind, body) cell pairs."""
    n = nbf.v4.new_notebook()
    n.cells = [
        nbf.v4.new_markdown_cell(f'# {title}\n\n{badge(name)}\n\n{intro}'),
    ]
    for kind, body in cells:
        if kind == 'md':
            n.cells.append(nbf.v4.new_markdown_cell(body))
        else:
            n.cells.append(nbf.v4.new_code_cell(body))
    n.cells.append(nbf.v4.new_markdown_cell(rust_pointer))
    n.metadata = {
        'kernelspec': {'display_name': 'Python 3', 'language': 'python', 'name': 'python3'},
        'language_info': {'name': 'python', 'version': '3'},
    }
    return n


def m1() -> nbf.NotebookNode:
    return nb(
        title='M1 — Four OO Pillars in Python (UFC/BJJ edition)',
        name='m1-pillars',
        intro=(
            'Python implementation of the four pillars that the Rust `m1-pillars` crate retargets '
            'as provable contracts: `oo-encapsulation-v1`, `oo-trait-substitutability-v1`, '
            '`oo-composition-over-inheritance-v1`, `oo-static-dispatch-zero-cost-v1`, '
            '`oo-object-safety-v1`.\n\n'
            'Domain: BJJ belts get up to four stripes before promotion; three Coaches motivate '
            'fighters in different styles; a Promotion books fights by composing a FightCard with '
            "Cornerman's notes. Run every cell top-to-bottom; each ends in `assert` statements "
            'that fail loudly if a property is broken.'
        ),
        cells=[
            md("""
                ## Encapsulation — `oo-encapsulation-v1`

                A BJJ belt holds 0 to 4 stripes before the practitioner gets promoted. `BeltStripes`
                keeps `_count` private and exposes `count` via a `@property`. Adding a 5th stripe
                must raise — that is the invariant.
            """),
            code("""
                class BeltStripes:
                    def __init__(self, max_stripes: int = 4):
                        self._count = 0
                        self._max = max_stripes

                    @property
                    def count(self) -> int:
                        return self._count

                    def add_stripe(self) -> None:
                        if self._count >= self._max:
                            raise ValueError('belt is full — promote to next color first')
                        self._count += 1


                belt = BeltStripes(max_stripes=4)
                for _ in range(4):
                    belt.add_stripe()
                assert belt.count == 4, f'expected 4 stripes, got {belt.count}'
                try:
                    belt.add_stripe()
                except ValueError:
                    pass  # expected — belt is full
                else:
                    raise AssertionError('invariant should have rejected a fifth stripe')
                print('encapsulation: stripes =', belt.count, '(belt full, ready to promote)')
            """),
            md("""
                ## Substitutability — `oo-trait-substitutability-v1`

                Three `Coach` impls: `HardcoreCoach`, `ChillCoach`, `StrategicCoach`. Each motivates
                a fighter in its own style. Liskov says any code parameterized over `Coach` must
                work with any impl — the observable property: output contains the fighter's name
                and is non-empty.
            """),
            code("""
                from abc import ABC, abstractmethod


                class Coach(ABC):
                    @abstractmethod
                    def motivate(self, fighter: str) -> str: ...


                class HardcoreCoach(Coach):
                    def motivate(self, fighter: str) -> str:
                        return f'Get in there {fighter}, no excuses.'


                class ChillCoach(Coach):
                    def motivate(self, fighter: str) -> str:
                        return f"you got this {fighter}, just flow"


                class StrategicCoach(Coach):
                    def motivate(self, fighter: str) -> str:
                        return f'{fighter} — work the jab, set up the takedown'


                for c in [HardcoreCoach(), ChillCoach(), StrategicCoach()]:
                    line = c.motivate('Khabib')
                    assert 'Khabib' in line, f'name lost in {type(c).__name__}'
                    assert len(line) > 0
                    print(f'{type(c).__name__:>18}: {line}')
            """),
            md("""
                ## Composition over inheritance — `oo-composition-over-inheritance-v1`

                A `Promotion` (UFC, ONE Championship, …) doesn't inherit from `FightCard`. It
                *composes* a `FightCard` and a `CornerNotes` log by value. Each `book_fight` call
                adds a row to the card AND appends a corner note — augmentation, not delegation.
            """),
            code("""
                class CornerNotes:
                    def __init__(self):
                        self.lines: list[str] = []

                    def jot(self, msg: str) -> None:
                        self.lines.append(msg)


                class FightCard:
                    def __init__(self):
                        self.fights: list[tuple[str, str]] = []

                    def add(self, fighter_a: str, fighter_b: str) -> None:
                        self.fights.append((fighter_a, fighter_b))


                class Promotion:
                    def __init__(self):
                        self.card = FightCard()
                        self.notes = CornerNotes()

                    def book_fight(self, fighter_a: str, fighter_b: str) -> None:
                        self.card.add(fighter_a, fighter_b)
                        self.notes.jot(f'booked: {fighter_a} vs {fighter_b}')


                ufc = Promotion()
                ufc.book_fight('Khabib', 'McGregor')
                assert ufc.card.fights == [('Khabib', 'McGregor')]
                assert ufc.notes.lines == ['booked: Khabib vs McGregor']
                print('composition: fights =', len(ufc.card.fights), 'notes =', len(ufc.notes.lines))
            """),
            md("""
                ## Polymorphism — `oo-object-safety-v1`

                A fighter's corner can hold any mix of coach styles. Python duck-typing is the
                closest analog to Rust's `Vec<Box<dyn Coach>>`. As long as each element responds
                to `motivate`, we iterate uniformly.
            """),
            code("""
                def assemble_corner(coaches: list[Coach], fighter: str) -> list[str]:
                    return [c.motivate(fighter) for c in coaches]


                lines = assemble_corner(
                    [HardcoreCoach(), ChillCoach(), StrategicCoach()],
                    'Khabib',
                )
                assert len(lines) == 3
                assert all('Khabib' in line for line in lines)
                print('object-safety: 3 dyn coaches in the corner, all on-message')
            """),
        ],
        rust_pointer=(
            '---\n'
            '**Rust port:** [`m1-pillars/src/lib.rs`](../m1-pillars/src/lib.rs) implements the same '
            'five contracts with `proptest`-driven property tests and `static_assertions` for '
            'layout. The Rust version proves *at compile time* what Python proves *at runtime*.'
        ),
    )


def m2() -> nbf.NotebookNode:
    return nb(
        title='M2 — Strategy, Decorator, Adapter in Python (UFC/BJJ edition)',
        name='m2-classical',
        intro=(
            'Three classical GoF patterns. The Rust `m2-classical` crate retargets them as '
            'provable contracts: `oo-strategy-v1`, `oo-decorator-delegation-v1`, '
            '`oo-adapter-compatibility-v1`.\n\n'
            'Domain: a `Matchmaking` Strategy ranks fighters three different ways; a '
            '`LoggingCoach` decorates any `Coach`; a `PromoterAdapter` bridges the legacy '
            '`OldSchoolPromoter` shouter API into the modern `Coach` trait.'
        ),
        cells=[
            md("""
                ## Strategy — `oo-strategy-v1`

                Three impls of `Matchmaking`: `EloRanking`, `WinStreakRanking`, `WeightClassRanking`.
                Each accepts a list of fighters and returns a ranked list. Substitutability says
                they must all be type-compatible at the call site even though they rank by
                different keys.
            """),
            code("""
                from abc import ABC, abstractmethod
                from dataclasses import dataclass


                @dataclass(frozen=True)
                class Fighter:
                    name: str
                    elo: int
                    win_streak: int
                    weight_lb: int


                class Matchmaking(ABC):
                    @abstractmethod
                    def rank(self, fighters: list[Fighter]) -> list[Fighter]: ...


                class EloRanking(Matchmaking):
                    def rank(self, fighters):
                        return sorted(fighters, key=lambda f: -f.elo)


                class WinStreakRanking(Matchmaking):
                    def rank(self, fighters):
                        return sorted(fighters, key=lambda f: -f.win_streak)


                class WeightClassRanking(Matchmaking):
                    def rank(self, fighters):
                        return sorted(fighters, key=lambda f: f.weight_lb)


                roster = [
                    Fighter('Khabib', elo=2200, win_streak=29, weight_lb=155),
                    Fighter('McGregor', elo=2050, win_streak=2, weight_lb=145),
                    Fighter('Adesanya', elo=2150, win_streak=6, weight_lb=185),
                ]

                # all three impls type-check at the same call site
                for m in [EloRanking(), WinStreakRanking(), WeightClassRanking()]:
                    out = m.rank(roster)
                    assert len(out) == 3, f'{type(m).__name__} lost a fighter'
                    assert isinstance(out[0], Fighter)
                    print(f'{type(m).__name__:>20}: top -> {out[0].name}')
            """),
            md("""
                ## Decorator — `oo-decorator-delegation-v1`

                `LoggingCoach` wraps any `Coach`, delegates to `inner.motivate` exactly once, and
                appends a log line. The wrapped impl's observable property is preserved: the
                fighter's name still appears in the decorated output.
            """),
            code("""
                class Coach(ABC):
                    @abstractmethod
                    def motivate(self, fighter: str) -> str: ...


                class HardcoreCoach(Coach):
                    def motivate(self, fighter):
                        return f'Get in there {fighter}, no excuses.'


                class LoggingCoach(Coach):
                    def __init__(self, inner: Coach):
                        self.inner = inner
                        self.log: list[str] = []

                    def motivate(self, fighter: str) -> str:
                        line = self.inner.motivate(fighter)        # delegate exactly once
                        self.log.append(f'motivated({fighter})')   # augment by appending
                        return line


                wrapped = LoggingCoach(HardcoreCoach())
                assert wrapped.motivate('Khabib') == 'Get in there Khabib, no excuses.'
                assert wrapped.log == ['motivated(Khabib)']
                # preserved property: name still appears in the decorated output
                assert 'Khabib' in wrapped.motivate('Khabib')
                print('decorator: log =', wrapped.log)
            """),
            md("""
                ## Adapter — `oo-adapter-compatibility-v1`

                `OldSchoolPromoter` is a legacy class with a `hype` method — it does NOT impl
                `Coach`. `PromoterAdapter` wraps it and exposes the `Coach` trait by routing
                `motivate` calls through `hype`.
            """),
            code("""
                class OldSchoolPromoter:
                    def __init__(self, volume: int = 1):
                        self.volume = volume

                    def hype(self, fighter: str) -> str:
                        return fighter.upper() + '!' * (self.volume + 1)


                class PromoterAdapter(Coach):
                    def __init__(self, legacy: OldSchoolPromoter):
                        self.legacy = legacy

                    def motivate(self, fighter: str) -> str:
                        return self.legacy.hype(fighter)


                adapter = PromoterAdapter(OldSchoolPromoter(volume=1))
                assert adapter.motivate('Khabib') == 'KHABIB!!'
                # round-trip equivalence: adapter produces what the legacy promoter would
                raw = OldSchoolPromoter(volume=1).hype('Khabib')
                assert adapter.motivate('Khabib') == raw
                print('adapter: Coach.motivate -> OldSchoolPromoter.hype round-trips')
            """),
        ],
        rust_pointer=(
            '---\n'
            '**Rust port:** [`m2-classical/src/lib.rs`](../m2-classical/src/lib.rs) implements all '
            'three patterns with proptest-driven round-trip + substitutability proofs. The '
            "decorator's single-delegation discipline is statically inspectable in Rust; Python "
            'relies on convention.'
        ),
    )


def m3() -> nbf.NotebookNode:
    return nb(
        title='M3 — Newtype + Session-type Builder in Python (UFC/BJJ edition)',
        name='m3-rust-specific',
        intro=(
            'Two patterns where Rust offers compile-time guarantees Python cannot match. The Rust '
            '`m3-rust-specific` crate proves them via `oo-newtype-zero-overhead-v1` and '
            '`oo-session-type-v1`.\n\n'
            'Domain: `FighterId` newtype tags a row in the UFC roster; the typestate `Builder` '
            'walks through `NeedsFighterA → NeedsFighterB → NeedsWeight → ReadyToBook` before '
            'producing a `FightBooking`.'
        ),
        cells=[
            md("""
                ## Newtype — `oo-newtype-zero-overhead-v1`

                Python's `typing.NewType` is a *semantic* hint for type checkers — at runtime
                `FighterId` IS `int`. Rust's `#[repr(transparent)] struct FighterId(u64)` is a
                distinct type that the borrow checker enforces but has identical layout.
            """),
            code("""
                from typing import NewType

                FighterId = NewType('FighterId', int)


                def fighter_card(fid: FighterId) -> str:
                    return f'roster row #{fid}'


                khabib_id = FighterId(155)
                assert fighter_card(khabib_id) == 'roster row #155'

                # The teaching contrast: at runtime, FighterId IS int. Python won't catch a mix-up.
                raw_int = 200
                assert fighter_card(raw_int) == 'roster row #200'  # type system never sees this
                assert isinstance(khabib_id, int)                   # FighterId IS int at runtime
                print('python: FighterId is int at runtime — distinction is type-checker only')
                print('rust:   FighterId is a distinct type with identical layout (zero-overhead)')
            """),
            md("""
                ## Session-type Builder — `oo-session-type-v1`

                This Python `Builder` accepts any call order and only validates at `book()`. The
                Rust version uses phantom states so illegal sequences fail at *compile* time —
                you literally cannot call `.book()` on a `Builder<NeedsWeight>`.
            """),
            code("""
                class FightBooking:
                    def __init__(self, fighter_a: str, fighter_b: str, weight_class: str):
                        self.fighter_a = fighter_a
                        self.fighter_b = fighter_b
                        self.weight_class = weight_class

                    def __repr__(self) -> str:
                        return (
                            f'FightBooking(fighter_a={self.fighter_a!r}, '
                            f'fighter_b={self.fighter_b!r}, weight_class={self.weight_class!r})'
                        )


                class Builder:
                    def __init__(self):
                        self.fighter_a: str | None = None
                        self.fighter_b: str | None = None
                        self.weight_class: str | None = None

                    def with_fighter_a(self, name: str) -> 'Builder':
                        self.fighter_a = name
                        return self

                    def with_fighter_b(self, name: str) -> 'Builder':
                        self.fighter_b = name
                        return self

                    def with_weight(self, weight: str) -> 'Builder':
                        self.weight_class = weight
                        return self

                    def book(self) -> FightBooking:
                        if any(v is None for v in (self.fighter_a, self.fighter_b, self.weight_class)):
                            raise ValueError('incomplete booking')
                        return FightBooking(self.fighter_a, self.fighter_b, self.weight_class)


                main_event = (
                    Builder()
                    .with_fighter_a('Khabib')
                    .with_fighter_b('McGregor')
                    .with_weight('Lightweight')
                    .book()
                )
                assert main_event.fighter_a == 'Khabib'
                assert main_event.fighter_b == 'McGregor'
                assert main_event.weight_class == 'Lightweight'
                print('main event booked:', main_event)
            """),
            md("""
                ### What Python cannot prevent

                The Python `Builder` happily accepts incomplete construction until `.book()` raises
                at runtime. In Rust, the typestate makes the *call itself* not compile — illegal
                states are unrepresentable.
            """),
            code("""
                # Python: incomplete booking is a RUNTIME error.
                try:
                    Builder().with_fighter_a('Khabib').book()
                except ValueError as e:
                    print('python runtime check:', e)
                else:
                    raise AssertionError('should have raised')

                # Rust equivalent would not COMPILE:
                #   let _ = Builder::new().with_fighter_a("Khabib").book();
                #                                                  ^^^^ method `book` not found
                #                                                       on `Builder<NeedsFighterB>`
                print('rust compile check: illegal transitions reject before the binary exists')
            """),
        ],
        rust_pointer=(
            '---\n'
            '**Rust port:** [`m3-rust-specific/src/lib.rs`](../m3-rust-specific/src/lib.rs) uses '
            '`#[repr(transparent)]` + `PhantomData<State>` for both contracts. '
            '`static_assertions::assert_eq_size!(FighterId, u64)` proves zero-overhead at compile '
            'time; the typestate phantom proves illegal-transition rejection.'
        ),
    )


def m4() -> nbf.NotebookNode:
    return nb(
        title='M4 — ADT vs Trait (the Expression Problem) in Python (UFC/BJJ edition)',
        name='m4-adt-vs-traits',
        intro=(
            'The closed-set sum-type alternative to open trait hierarchies. The Rust '
            '`m4-adt-vs-traits` crate contrasts both styles using a `FightWin` sum-type and a '
            '`HasPoints` trait. Python 3.10+ structural pattern matching gives us the ADT side; '
            'ABC gives us the trait side.\n\n'
            'Domain: three ways a fight can be won — KnockoutWin (round-bonus), SubmissionWin '
            "(round-bonus), DecisionWin (judges' score spread). Each has its own point formula."
        ),
        cells=[
            md('## Sum-type via `dataclass` + `match`'),
            code("""
                from dataclasses import dataclass


                @dataclass(frozen=True)
                class KnockoutWin:
                    round: int


                @dataclass(frozen=True)
                class SubmissionWin:
                    round: int


                @dataclass(frozen=True)
                class DecisionWin:
                    score_diff: int


                FightWin = KnockoutWin | SubmissionWin | DecisionWin


                def points_adt(w: FightWin) -> int:
                    match w:
                        case KnockoutWin(round=r):
                            return (6 - r) * 5
                        case SubmissionWin(round=r):
                            return (6 - r) * 4
                        case DecisionWin(score_diff=s):
                            return s
                    raise ValueError('unreachable')  # only fires if a new variant slips in


                wins = [KnockoutWin(round=1), SubmissionWin(round=2), DecisionWin(score_diff=3)]
                pts = [points_adt(w) for w in wins]
                assert pts[0] == 25  # (6-1)*5
                assert pts[1] == 16  # (6-2)*4
                assert pts[2] == 3
                print('adt points:', pts, '(early KO worth 25; decision worth score_diff)')
            """),
            md('## Trait alternative — open hierarchy via ABC'),
            code("""
                from abc import ABC, abstractmethod


                class HasPoints(ABC):
                    @abstractmethod
                    def points(self) -> int: ...


                class KnockoutWinT(HasPoints):
                    def __init__(self, round_: int):
                        self.round = round_

                    def points(self) -> int:
                        return (6 - self.round) * 5


                class SubmissionWinT(HasPoints):
                    def __init__(self, round_: int):
                        self.round = round_

                    def points(self) -> int:
                        return (6 - self.round) * 4


                class DecisionWinT(HasPoints):
                    def __init__(self, score_diff: int):
                        self.score_diff = score_diff

                    def points(self) -> int:
                        return self.score_diff


                trait_wins: list[HasPoints] = [
                    KnockoutWinT(round_=1),
                    SubmissionWinT(round_=2),
                    DecisionWinT(score_diff=3),
                ]
                trait_pts = [w.points() for w in trait_wins]

                # ADT and trait styles agree on every win type
                for adt, t in zip(pts, trait_pts, strict=True):
                    assert adt == t
                print('trait points:', trait_pts)
            """),
            md("""
                ## The trade-off

                - **ADT (closed):** easy to add a new *operation* (`prestige_multiplier`,
                  `is_finish`) without touching variants; hard to add a new *variant* without
                  rewriting every `match`.
                - **Trait (open):** easy to add a new *type* (a new win category subclassing
                  `HasPoints`); hard to add a new *operation* without touching every type.

                This is the **expression problem.** Rust gives you both: `enum` for closed sets,
                trait for open.
            """),
            code("""
                # Adding a new operation is one function on the ADT side
                def prestige_multiplier_adt(w: FightWin) -> float:
                    match w:
                        case KnockoutWin():
                            return 1.5  # KOs go on the highlight reel
                        case SubmissionWin():
                            return 1.4  # subs draw nearly as much hype
                        case DecisionWin():
                            return 1.0
                    raise ValueError('unreachable')


                prestige = [prestige_multiplier_adt(w) for w in wins]
                assert prestige == [1.5, 1.4, 1.0]
                print('adt prestige multipliers:', prestige)
            """),
        ],
        rust_pointer=(
            '---\n'
            '**Rust port:** [`m4-adt-vs-traits/src/lib.rs`](../m4-adt-vs-traits/src/lib.rs) '
            'implements both styles. The `enum FightWin` + `points()` function gives you the '
            'closed-set; `trait HasPoints` + impls give you the open-set. Pick by which axis you '
            'expect to grow.'
        ),
    )


def m5() -> nbf.NotebookNode:
    return nb(
        title='M5 — Capstone: Cornerman in Python (UFC/BJJ edition)',
        name='m5-capstone',
        intro=(
            "The Python 'before' picture that the Rust capstone refactors. A `Cornerman` "
            'hierarchy with three subclasses (head coach, striking coach, grappling coach) and a '
            '`FighterCorner` that composes them via `Vec<Box<dyn Cornerman>>` in Rust. This '
            'notebook is the original; the Rust crate is the proof bundle.'
        ),
        cells=[
            md("""
                ## The Python hierarchy

                Three cornermen inherit from `Cornerman`. Each gives round-specific advice via its
                own channel — head coach, striking coach, grappling coach. The base class declares
                the contract; subclasses provide the implementation.
            """),
            code("""
                from abc import ABC, abstractmethod


                class CornermanError(Exception):
                    pass


                class Cornerman(ABC):
                    @abstractmethod
                    def advise(self, round_: int) -> str: ...


                class HeadCoach(Cornerman):
                    def __init__(self, fighter: str):
                        self.fighter = fighter

                    def advise(self, round_: int) -> str:
                        return f'head[{self.fighter}] R{round_}: control the cage, breathe.'


                class StrikingCoach(Cornerman):
                    def __init__(self, focus: str):
                        self.focus = focus

                    def advise(self, round_: int) -> str:
                        return f'striking[{self.focus}] R{round_}: jab high, kick low.'


                class GrapplingCoach(Cornerman):
                    def __init__(self, style: str):
                        self.style = style

                    def advise(self, round_: int) -> str:
                        return f'grappling[{self.style}] R{round_}: posture in guard, hunt the back.'


                corner: list[Cornerman] = [
                    HeadCoach('Khabib'),
                    StrikingCoach('jab-cross'),
                    GrapplingCoach('Sambo'),
                ]
                for c in corner:
                    print(c.advise(1))
            """),
            md("""
                ## Composition for the orchestrator

                `FighterCorner` doesn't inherit from `Cornerman` — it *holds* a list of them.
                Composition over inheritance.
            """),
            code("""
                class FighterCorner:
                    def __init__(self):
                        self.cornermen: list[Cornerman] = []

                    def add(self, c: Cornerman) -> None:
                        self.cornermen.append(c)

                    def advise_all(self, round_: int) -> list[str]:
                        return [c.advise(round_) for c in self.cornermen]


                corner = FighterCorner()
                corner.add(HeadCoach('Khabib'))
                corner.add(StrikingCoach('jab-cross'))
                corner.add(GrapplingCoach('Sambo'))

                advice = corner.advise_all(3)
                assert len(advice) == 3
                assert all('R3' in line for line in advice)
                assert advice[0].startswith('head')
                assert advice[1].startswith('striking')
                assert advice[2].startswith('grappling')
                for line in advice:
                    print(line)
            """),
            md("""
                ## What the Rust port adds

                The Rust `m5-capstone` crate proves four properties Python cannot:

                1. **`oo-trait-substitutability-v1`** — proptest random `(round, cornerman)` pairs
                   all return `Ok` non-empty strings.
                2. **`oo-object-safety-v1`** — `Vec<Box<dyn Cornerman>>` compiles; method dispatch
                   through the vtable is the test.
                3. **`oo-composition-over-inheritance-v1`** — `FighterCorner` has zero
                   method-forwarding fields; behaviour is composed, not inherited.
                4. **`oo-encapsulation-v1`** — the internal `Vec` is private; access goes through
                   `add` / `advise_all`.

                Python's runtime checks correspond to Rust's compile-time guarantees plus
                proptest's random-input verification.
            """),
        ],
        rust_pointer=(
            '---\n'
            '**Rust port:** [`m5-capstone/src/lib.rs`](../m5-capstone/src/lib.rs) holds the proof '
            'bundle. Run `cargo test -p m5-capstone --release` to execute the contract suite, or '
            '`cargo run --release --bin m5-capstone` to see the runtime marker.'
        ),
    )


def main() -> None:
    out = Path(__file__).resolve().parent.parent / 'notebooks'
    out.mkdir(exist_ok=True)
    notebooks = {
        'm1-pillars': m1(),
        'm2-classical': m2(),
        'm3-rust-specific': m3(),
        'm4-adt-vs-traits': m4(),
        'm5-capstone': m5(),
    }
    for name, n in notebooks.items():
        p = out / f'{name}.ipynb'
        with p.open('w', encoding='utf-8') as fh:
            nbf.write(n, fh)
        print(f'wrote {p}')


if __name__ == '__main__':
    main()
