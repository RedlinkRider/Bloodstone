use super::Objects;
use crate::types::ClassId;

#[test]
fn a_free_place_is_used_again() {
    let mut objects = Objects::default();
    let create = |objects: &mut Objects| objects.create(ClassId::new(0), 1, 1_000);
    for number in 1..4 {
        assert_eq!(create(&mut objects), Ok(number));
    }
    let bytes = objects.bytes();
    let old = objects.object(2).unwrap();
    objects.free(2);
    objects.free(2);
    objects.free(0);
    assert_eq!(objects.bytes(), bytes / 3 * 2);
    assert_eq!((objects.object(2), objects.object(0)), (None, None));

    assert_eq!(create(&mut objects), Ok(2));
    assert_eq!(create(&mut objects), Ok(4));
    assert_ne!(objects.object(2), Some(old));
    assert_eq!(objects.number(old), Ok(0));
}
