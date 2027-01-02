use super::Place;
use crate::vm::run::int_from_bits;

#[test]
fn a_place_survives_as_a_number() {
    for place in [
        Place::Nowhere,
        Place::Register(0),
        Place::Register(1 << 40),
        Place::Field(1, 0),
        Place::Field(u32::MAX, u16::MAX),
        Place::Field(0x1234_5678, 0x9abc),
        Place::Element(1, 0),
        Place::Element(u32::MAX, (1 << 29) - 1),
        Place::Element(0x1234_5678, 0x1234_5678),
    ] {
        assert_eq!(Place::from_bits(place.to_bits()), place);
        assert_eq!(int_from_bits(place.to_bits()) == 0, place == Place::Nowhere);
    }
    assert_eq!(Place::Nowhere.to_bits(), 0);
}

#[test]
fn a_struct_within_a_struct_lies_further_on() {
    assert_eq!(Place::Nowhere.field(3), Some(Place::Nowhere));
    assert_eq!(Place::Register(7).field(3), Some(Place::Register(10)));
    assert_eq!(Place::Field(7, 2).field(3), Some(Place::Field(7, 5)));
    assert_eq!(Place::Field(7, u16::MAX).field(1), None);
    assert_eq!(Place::Element(7, 2).field(3), Some(Place::Element(7, 5)));
    assert_eq!(Place::Element(7, (1 << 29) - 1).field(1), None);
}
