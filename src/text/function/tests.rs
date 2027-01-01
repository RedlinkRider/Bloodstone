use super::*;

#[test]
fn each_function_has_its_own_entry() {
    for (index, entry) in ALL.iter().enumerate() {
        assert_eq!(entry.function as usize, index, "{}", entry.name);
        assert_eq!(TextFunction::find(entry.name), Some(entry.function));
    }
    // The last one has an entry too.
    assert_eq!(ALL.len(), TextFunction::AppendFormat as usize + 1);
}

#[test]
fn functions_are_found_by_their_names() {
    let found = TextFunction::find("codepointCOUNT");
    assert_eq!(found, Some(TextFunction::CodePointCount));
    assert_eq!(TextFunction::find("Len"), None);
    assert_eq!(TextFunction::Mid.name(), "Mid");
    assert_eq!(TextFunction::Mid.results(), [Type::String]);
    assert_eq!(TextFunction::Replace.results(), []);
    assert_eq!(TextFunction::GetNextCodePoint.results(), [Type::Int; 2]);
    assert_eq!(TextFunction::Mid.width(), 3);
    assert_eq!(TextFunction::CharUpper.width(), 1);
    assert!(TextFunction::Format.has_format() && TextFunction::AppendFormat.has_format());
    assert!(!TextFunction::GetNextCodePoint.has_format());
}
