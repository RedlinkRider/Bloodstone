//! Quaternions, which turn vectors: `x`, `y` and `z` tell the axis and `w` how far.
//! The results are those of UZDoom 5.0.4 but for the last digits.

use crate::maths::{Maths, root};
use crate::types::Type;

pub(crate) type Quaternion = [f64; 4];

/// The one that turns by `right` and then by `left`.
pub(crate) fn product(left: Quaternion, right: Quaternion) -> Quaternion {
    let ([ax, ay, az, aw], [bx, by, bz, bw]) = (left, right);
    [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]
}

/// The vector after a turn.
pub(crate) fn turned(by: Quaternion, [a, b, c]: [f64; 3]) -> [f64; 3] {
    let [x, y, z, w] = by;
    let back = [-x, -y, -z, w];
    let [a, b, c, _] = product(by, product([a, b, c, 0.0], back));
    [a, b, c]
}

/// A function that scripts call as in `Quat.SLerp(from, to, 0.5)`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum QuatFunction {
    FromAngles,
    AxisAngle,
    /// Goes from one rotation to another in a straight line.
    NLerp,
    /// The same with an even speed.
    SLerp,
}

type Parameters = &'static [(&'static str, Type)];

const TWO_AND_PART: Parameters = &[
    ("from", Type::Quat),
    ("to", Type::Quat),
    ("t", Type::Double),
];

const ALL: [(&str, QuatFunction, Parameters); 4] = [
    (
        "FromAngles",
        QuatFunction::FromAngles,
        &[
            ("yaw", Type::Double),
            ("pitch", Type::Double),
            ("roll", Type::Double),
        ],
    ),
    (
        "AxisAngle",
        QuatFunction::AxisAngle,
        &[("xyz", Type::Vector3), ("angle", Type::Double)],
    ),
    ("NLerp", QuatFunction::NLerp, TWO_AND_PART),
    ("SLerp", QuatFunction::SLerp, TWO_AND_PART),
];

impl QuatFunction {
    /// The most numbers that the arguments of one have.
    pub(crate) const MAX_WIDTH: usize = 9;

    pub(crate) fn find(name: &str) -> Option<Self> {
        let found = ALL.iter().find(|it| it.0.eq_ignore_ascii_case(name));
        found.map(|it| it.1)
    }

    pub(crate) fn name(self) -> &'static str {
        let found = ALL.iter().find(|it| it.1 == self);
        found.map_or("", |it| it.0)
    }

    /// The names and types of the parameters.
    pub(crate) fn parameters(self) -> Parameters {
        let found = ALL.iter().find(|it| it.1 == self);
        found.map_or(&[], |it| it.2)
    }

    /// How many numbers the arguments have together.
    pub(crate) fn width(self) -> usize {
        self.parameters().iter().map(|it| it.1.width()).sum()
    }

    /// The result for the numbers of all arguments in a row.
    pub(crate) fn of(self, numbers: [f64; Self::MAX_WIDTH]) -> Quaternion {
        let [a, b, c, d, e, f, g, h, part] = numbers;
        let (from, to) = ([a, b, c, d], [e, f, g, h]);
        match self {
            Self::FromAngles => {
                let (yaw, pitch) = (about([0.0, 0.0, 1.0], a), about([0.0, 1.0, 0.0], b));
                product(product(yaw, pitch), about([1.0, 0.0, 0.0], c))
            }
            Self::AxisAngle => about([a, b, c], d),
            Self::NLerp => straight(from, to, part),
            Self::SLerp => even(from, to, part),
        }
    }
}

/// The turn about an axis by an angle in degrees.
fn about([x, y, z]: [f64; 3], angle: f64) -> Quaternion {
    let half = angle * 0.5;
    // An axis without a length gives no number.
    let factor = Maths::Sin.of(half) / root(x * x + y * y + z * z);
    [x * factor, y * factor, z * factor, Maths::Cos.of(half)]
}

fn straight(from: Quaternion, to: Quaternion, part: f64) -> Quaternion {
    mixed(from, 1.0 - part, to, part)
}

fn even(from: Quaternion, to: Quaternion, part: f64) -> Quaternion {
    let [a, b, c, d] = from;
    let [e, f, g, h] = to;
    let near = a * e + b * f + c * g + d * h;
    // Both `to` and its opposite turn alike. This takes the shorter way.
    let (to, near) = if near < 0.0 {
        (to.map(|it| -it), -near)
    } else {
        (to, near)
    };
    if near > 0.9995 {
        return straight(from, to, part);
    }
    let angle = Maths::ACos.of(near);
    let sine = |part: f64| Maths::Sin.of(angle * part);
    mixed(from, sine(1.0 - part), to, sine(part))
}

/// Some of both, with the length 1. If nothing is left of them, all numbers are 0.
fn mixed(from: Quaternion, much: f64, to: Quaternion, more: f64) -> Quaternion {
    let [a, b, c, d] = from.map(|it| it * much);
    let [e, f, g, h] = to.map(|it| it * more);
    let sum = [a + e, b + f, c + g, d + h];
    let [x, y, z, w] = sum;
    let length = root(x * x + y * y + z * z + w * w);
    let factor = if length == 0.0 { 0.0 } else { 1.0 / length };
    sum.map(|it| it * factor)
}

#[cfg(test)]
mod tests;
