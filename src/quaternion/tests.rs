use super::{QuatFunction, Quaternion, product, turned};

const X: Quaternion = [1.0, 0.0, 0.0, 0.0];
const Y: Quaternion = [0.0, 1.0, 0.0, 0.0];
const Z: Quaternion = [0.0, 0.0, 1.0, 0.0];
const ONE: Quaternion = [0.0, 0.0, 0.0, 1.0];

fn near(left: &[f64], right: &[f64]) -> bool {
    left.len() == right.len() && left.iter().zip(right).all(|(a, b)| (a - b).abs() < 1e-6)
}

fn call(function: QuatFunction, numbers: &[f64]) -> Quaternion {
    assert_eq!(numbers.len(), function.width());
    // What lies behind the arguments does not matter.
    let mut all = [f64::NAN; QuatFunction::MAX_WIDTH];
    all[..numbers.len()].copy_from_slice(numbers);
    function.of(all)
}

/// These rules define the product of quaternions.
#[test]
fn quaternions_multiply_by_the_rules() {
    let minus = |it: Quaternion| it.map(|it| 0.0 - it);

    assert_eq!([product(X, Y), product(Y, Z), product(Z, X)], [Z, X, Y]);
    let backwards = [product(Y, X), product(Z, Y), product(X, Z)];
    assert_eq!(backwards, [Z, X, Y].map(minus));
    for part in [X, Y, Z] {
        assert_eq!(product(part, part), minus(ONE));
        assert_eq!([product(part, ONE), product(ONE, part)], [part; 2]);
    }
    assert_eq!(product(ONE, ONE), ONE);
}

#[test]
fn angles_turn_about_the_axes() {
    let turn = |yaw, pitch, roll| {
        let by = call(QuatFunction::FromAngles, &[yaw, pitch, roll]);
        turned(by, [1.0, 2.0, 3.0])
    };
    assert!(near(&turn(0.0, 0.0, 0.0), &[1.0, 2.0, 3.0]));
    assert!(near(&turn(90.0, 0.0, 0.0), &[-2.0, 1.0, 3.0]));
    assert!(near(&turn(0.0, 90.0, 0.0), &[3.0, 2.0, -1.0]));
    assert!(near(&turn(0.0, 0.0, 90.0), &[1.0, -3.0, 2.0]));
    // The roll comes first, and the yaw last.
    assert!(near(&turn(90.0, 90.0, 0.0), &[-2.0, 3.0, -1.0]));
    assert!(near(&turn(90.0, 0.0, 90.0), &[3.0, 1.0, 2.0]));
    assert!(near(&turn(0.0, 90.0, 90.0), &[2.0, -3.0, -1.0]));
}

#[test]
fn an_axis_can_have_any_length_but_0() {
    let turn = |axis: [f64; 3], angle| {
        let [x, y, z] = axis;
        call(QuatFunction::AxisAngle, &[x, y, z, angle])
    };
    let corner = turned(turn([5.0, 5.0, 5.0], 120.0), [1.0, 2.0, 3.0]);
    assert!(near(&corner, &[3.0, 1.0, 2.0]));
    assert!(near(&turn([0.0, 0.0, 9.0], 180.0), &Z));
    assert!(turn([0.0; 3], 90.0)[..3].iter().all(|it| it.is_nan()));
}

#[test]
fn rotations_mix() {
    let z = |angle: f64| {
        let half = angle.to_radians() / 2.0;
        [0.0, 0.0, half.sin(), half.cos()]
    };
    let mix = |function, from: Quaternion, to: Quaternion, part| {
        call(function, &[&from[..], &to[..], &[part][..]].concat())
    };
    let (even, straight) = (QuatFunction::SLerp, QuatFunction::NLerp);
    for function in [even, straight] {
        assert!(near(&mix(function, z(10.0), z(90.0), 0.0), &z(10.0)));
        assert!(near(&mix(function, z(10.0), z(90.0), 0.5), &z(50.0)));
        assert!(near(&mix(function, z(10.0), z(90.0), 1.0), &z(90.0)));
        // Nearly the same rotation.
        assert!(near(&mix(function, z(10.0), z(10.1), 0.5), &z(10.05)));
    }
    assert!(near(&mix(even, z(0.0), z(120.0), 0.25), &z(30.0)));
    assert!(!near(&mix(straight, z(0.0), z(120.0), 0.25), &z(30.0)));
    // Only `SLerp` takes the shorter way.
    let opposite = z(120.0).map(|it| -it);
    assert!(near(&mix(even, z(0.0), opposite, 0.25), &z(30.0)));
    assert!(near(&mix(straight, z(0.0), opposite, 0.5), &z(-120.0)));
    assert_eq!(mix(straight, ONE, ONE.map(|it| -it), 0.5), [0.0; 4]);
    assert_eq!(mix(even, ONE, ONE.map(|it| -it), 0.5), ONE);
}

#[test]
fn no_function_has_more_numbers_than_there_is_room_for() {
    let widths = super::ALL.map(|it| it.1.width());
    assert_eq!(widths, [3, 4, 9, 9]);
}
