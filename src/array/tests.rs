use super::ALL;

#[test]
fn each_function_stands_at_its_place() {
    for (index, entry) in ALL.iter().enumerate() {
        assert_eq!(entry.function as usize, index, "{}", entry.name);
    }
}
