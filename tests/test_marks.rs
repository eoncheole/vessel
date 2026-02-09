use std::path::PathBuf;
use vessel::core::marks::Marks;

#[test]
fn test_new_marks_is_empty() {
    let marks = Marks::new();
    assert!(marks.list().is_empty());
}

#[test]
fn test_set_and_get_mark() {
    let mut marks = Marks::new();
    marks.set('a', PathBuf::from("/home")).unwrap();
    assert_eq!(marks.get('a'), Some(&PathBuf::from("/home")));
}

#[test]
fn test_get_nonexistent_mark() {
    let marks = Marks::new();
    assert_eq!(marks.get('z'), None);
}

#[test]
fn test_set_invalid_register_uppercase() {
    let mut marks = Marks::new();
    let result = marks.set('A', PathBuf::from("/home"));
    assert!(result.is_err());
}

#[test]
fn test_set_invalid_register_digit() {
    let mut marks = Marks::new();
    let result = marks.set('1', PathBuf::from("/home"));
    assert!(result.is_err());
}

#[test]
fn test_set_invalid_register_special() {
    let mut marks = Marks::new();
    let result = marks.set('!', PathBuf::from("/home"));
    assert!(result.is_err());
}

#[test]
fn test_all_lowercase_registers_valid() {
    let mut marks = Marks::new();
    for c in 'a'..='z' {
        marks
            .set(c, PathBuf::from(format!("/dir/{c}")))
            .unwrap();
    }
    assert_eq!(marks.list().len(), 26);
}

#[test]
fn test_overwrite_mark() {
    let mut marks = Marks::new();
    marks.set('a', PathBuf::from("/old")).unwrap();
    marks.set('a', PathBuf::from("/new")).unwrap();
    assert_eq!(marks.get('a'), Some(&PathBuf::from("/new")));
}

#[test]
fn test_remove_mark() {
    let mut marks = Marks::new();
    marks.set('a', PathBuf::from("/home")).unwrap();
    marks.remove('a');
    assert_eq!(marks.get('a'), None);
}

#[test]
fn test_remove_nonexistent_mark_is_noop() {
    let mut marks = Marks::new();
    marks.remove('z'); // should not panic
}

#[test]
fn test_list_sorted_by_register() {
    let mut marks = Marks::new();
    marks.set('c', PathBuf::from("/c")).unwrap();
    marks.set('a', PathBuf::from("/a")).unwrap();
    marks.set('b', PathBuf::from("/b")).unwrap();
    let list = marks.list();
    assert_eq!(list.len(), 3);
    assert_eq!(list[0].0, 'a');
    assert_eq!(list[1].0, 'b');
    assert_eq!(list[2].0, 'c');
}

#[test]
fn test_list_empty() {
    let marks = Marks::new();
    assert!(marks.list().is_empty());
}

#[test]
fn test_default_is_same_as_new() {
    let marks = Marks::default();
    assert!(marks.list().is_empty());
}
