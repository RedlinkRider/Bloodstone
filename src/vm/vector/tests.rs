use super::product;

const X: [f64; 4] = [1.0, 0.0, 0.0, 0.0];
const Y: [f64; 4] = [0.0, 1.0, 0.0, 0.0];
const Z: [f64; 4] = [0.0, 0.0, 1.0, 0.0];
const ONE: [f64; 4] = [0.0, 0.0, 0.0, 1.0];

/// These rules define the product of quaternions.
#[test]
fn quaternions_multiply_by_the_rules() {
    let minus = |it: [f64; 4]| it.map(|it| 0.0 - it);

    assert_eq!([product(X, Y), product(Y, Z), product(Z, X)], [Z, X, Y]);
    let backwards = [product(Y, X), product(Z, Y), product(X, Z)];
    assert_eq!(backwards, [Z, X, Y].map(minus));
    for part in [X, Y, Z] {
        assert_eq!(product(part, part), minus(ONE));
        assert_eq!([product(part, ONE), product(ONE, part)], [part; 2]);
    }
    assert_eq!(product(ONE, ONE), ONE);
}
