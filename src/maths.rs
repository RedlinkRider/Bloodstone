//! The functions of mathematics that are part of the language, with the results of
//! UZDoom 5.0.4 but for the last digits. Angles are in degrees.

use std::f64::consts::TAU;
use std::sync::LazyLock;

use crate::double;

/// A function that no script declares.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum BuiltIn {
    Extreme(Extreme),
    /// `clamp(value, low, high)`
    Clamp,
    Abs,
    /// `atan2(y, x)`
    ATan2,
    /// The same with `x` first.
    VectorAngle,
    Maths(Maths),
}

/// Those that are more than a function of a `double`, with their names.
const BUILT_IN: [(&str, BuiltIn); 6] = [
    ("min", BuiltIn::Extreme(Extreme::Min)),
    ("max", BuiltIn::Extreme(Extreme::Max)),
    ("clamp", BuiltIn::Clamp),
    ("abs", BuiltIn::Abs),
    ("atan2", BuiltIn::ATan2),
    ("vectorangle", BuiltIn::VectorAngle),
];

impl BuiltIn {
    #[cfg_attr(not(test), expect(dead_code, reason = "scripts cannot call them yet"))]
    pub(crate) fn find(name: &str) -> Option<Self> {
        let found = BUILT_IN.iter().find(|it| it.0.eq_ignore_ascii_case(name));
        let found = found.map(|it| it.1);
        found.or_else(|| Maths::find(name).map(Self::Maths))
    }

    pub(crate) fn name(self) -> &'static str {
        if let Self::Maths(function) = self {
            return function.name();
        }
        let found = BUILT_IN.iter().find(|it| it.1 == self);
        found.map_or("", |it| it.0)
    }
}

/// Which of several numbers is meant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Extreme {
    Min,
    Max,
}

impl Extreme {
    /// The one that is meant. It is `right` if both are equal.
    // QUIRK(the-smaller-of-a-number-and-none): it is also `right` if one of them is
    // not a number. Seen in UZDoom 5.0.4.
    pub(crate) fn of<T: PartialOrd>(self, left: T, right: T) -> T {
        let is_left = match self {
            Self::Min => left < right,
            Self::Max => left > right,
        };
        if is_left { left } else { right }
    }
}

/// The angle of a point seen from 0, from -180 to 180 degrees.
pub(crate) fn direction(y: f64, x: f64) -> f64 {
    libm::atan2(y, x).to_degrees()
}

/// A function that makes one `double` of another. It fits in an instruction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Maths {
    Exp,
    Log,
    Log10,
    Sqrt,
    Ceil,
    Floor,
    Round,
    /// The same number without a sign. Scripts use [`BuiltIn::Abs`].
    Abs,
    Sin,
    Cos,
    Tan,
    ASin,
    ACos,
    ATan,
    SinH,
    CosH,
    TanH,
}

/// All of them with their names.
const ALL: [(&str, Maths); 17] = [
    ("exp", Maths::Exp),
    ("log", Maths::Log),
    ("log10", Maths::Log10),
    ("sqrt", Maths::Sqrt),
    ("ceil", Maths::Ceil),
    ("floor", Maths::Floor),
    ("round", Maths::Round),
    ("abs", Maths::Abs),
    ("sin", Maths::Sin),
    ("cos", Maths::Cos),
    ("tan", Maths::Tan),
    ("asin", Maths::ASin),
    ("acos", Maths::ACos),
    ("atan", Maths::ATan),
    ("sinh", Maths::SinH),
    ("cosh", Maths::CosH),
    ("tanh", Maths::TanH),
];

impl Maths {
    pub(crate) fn find(name: &str) -> Option<Self> {
        let found = ALL.iter().find(|it| it.0.eq_ignore_ascii_case(name));
        found.map(|it| it.1)
    }

    pub(crate) fn name(self) -> &'static str {
        let found = ALL.iter().find(|it| it.1 == self);
        found.map_or("", |it| it.0)
    }

    pub(crate) fn of(self, value: f64) -> f64 {
        match self {
            Self::Exp => exponential(value),
            Self::Log => libm::log(value),
            Self::Log10 => libm::log10(value),
            Self::Sqrt => root(value),
            Self::Ceil => value.ceil(),
            Self::Floor => value.floor(),
            Self::Round => value.round(),
            Self::Abs => value.abs(),
            Self::Sin => sine(angle(value)),
            Self::Cos => sine(angle(value).wrapping_add(QUARTER)),
            Self::Tan => tangent(value.to_radians()),
            Self::ASin => libm::asin(value).to_degrees(),
            Self::ACos => libm::acos(value).to_degrees(),
            Self::ATan => libm::atan(value).to_degrees(),
            Self::SinH => libm::sinh(value),
            Self::CosH => libm::cosh(value),
            Self::TanH => libm::tanh(value),
        }
    }
}

/// The largest number instead of an endless one.
// QUIRK(roots-and-powers-without-a-result): seen in UZDoom 5.0.4.
fn exponential(value: f64) -> f64 {
    let result = libm::exp(value);
    if result == f64::INFINITY {
        f64::MAX
    } else {
        result
    }
}

/// The square root.
// QUIRK(roots-and-powers-without-a-result): seen in UZDoom 5.0.4.
pub(crate) fn root(value: f64) -> f64 {
    if value <= 0.0 {
        0.0
    } else if value == f64::INFINITY {
        f64::NAN
    } else {
        value.sqrt()
    }
}

/// The tangent of an angle in radians.
// QUIRK(sines-come-from-a-table): the tangent does not, but it is 0 for angles
// that are too large. Seen in UZDoom 5.0.4.
fn tangent(radians: f64) -> f64 {
    if radians.is_finite() && radians.abs() > 1_073_741_824.0 {
        return 0.0;
    }
    libm::tan(radians)
}

/// A quarter of a full turn, which is 2 to the power of 32.
const QUARTER: u32 = 1 << 30;

/// How many steps of the table a quarter turn has.
const STEPS: u32 = 2048;

/// How far two steps of the table are apart.
const STEP: u32 = QUARTER / STEPS;

/// The sines of the steps of the first quarter turn, with both of its ends.
static SINES: LazyLock<Vec<f32>> = LazyLock::new(|| {
    let steps = (0..=STEPS).map(|step| f64::from(step) * (TAU / f64::from(4 * STEPS)));
    #[expect(clippy::cast_possible_truncation, reason = "UZDoom has 32 bits too")]
    let sines = steps.map(|it| libm::sin(it) as f32);
    sines.collect()
});

/// Rounds an angle in degrees to whole parts of a turn. One that is too large becomes
/// 0.
fn angle(degrees: f64) -> u32 {
    let parts = degrees * (f64::from(QUARTER) / 90.0);
    double::to_uint(parts.round_ties_even())
}

/// The sine of an angle in parts of a turn.
// QUIRK(sines-come-from-a-table): seen in UZDoom 5.0.4.
fn sine(angle: u32) -> f64 {
    const HALF: u32 = 2 * QUARTER;
    // The second quarter turn runs back through the first, and the other half
    // of the turn is the same with a minus.
    let within = angle % HALF;
    let mirrored = within.min(HALF - within);
    let at = |step: u32| -> f64 { SINES.get(step as usize).copied().unwrap_or(0.0).into() };
    let (step, rest) = (mirrored / STEP, mirrored % STEP);
    // Between two steps, both count by how near they are. The distance is one less
    // than it should be, as in UZDoom.
    let distance = STEP - 1;
    let sum = at(step) * f64::from(distance - rest) + at(step + 1) * f64::from(rest);
    let value = sum * (1.0 / f64::from(distance));
    if angle < HALF { value } else { -value }
}

#[cfg(test)]
mod tests;
