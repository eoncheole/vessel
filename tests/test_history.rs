use std::path::PathBuf;
use vessel::core::history::NavigationHistory;

#[test]
fn test_new_history_is_empty() {
    let hist = NavigationHistory::new();
    assert!(!hist.can_go_back());
    assert!(!hist.can_go_forward());
}

#[test]
fn test_push_enables_go_back() {
    let mut hist = NavigationHistory::new();
    hist.push(PathBuf::from("/home"));
    assert!(hist.can_go_back());
    assert!(!hist.can_go_forward());
}

#[test]
fn test_go_back_returns_previous() {
    let mut hist = NavigationHistory::new();
    hist.push(PathBuf::from("/home"));
    hist.push(PathBuf::from("/home/docs"));
    let prev = hist.go_back(PathBuf::from("/home/docs/sub"));
    assert_eq!(prev, Some(PathBuf::from("/home/docs")));
}

#[test]
fn test_go_back_then_forward() {
    let mut hist = NavigationHistory::new();
    hist.push(PathBuf::from("/a"));
    hist.push(PathBuf::from("/b"));
    // Currently at /c, go back to /b
    let prev = hist.go_back(PathBuf::from("/c")).unwrap();
    assert_eq!(prev, PathBuf::from("/b"));
    assert!(hist.can_go_forward());
    // Go forward to /c
    let next = hist.go_forward(PathBuf::from("/b")).unwrap();
    assert_eq!(next, PathBuf::from("/c"));
}

#[test]
fn test_go_back_on_empty_returns_none() {
    let mut hist = NavigationHistory::new();
    assert_eq!(hist.go_back(PathBuf::from("/current")), None);
}

#[test]
fn test_go_forward_on_empty_returns_none() {
    let mut hist = NavigationHistory::new();
    assert_eq!(hist.go_forward(PathBuf::from("/current")), None);
}

#[test]
fn test_push_clears_forward_stack() {
    let mut hist = NavigationHistory::new();
    hist.push(PathBuf::from("/a"));
    hist.push(PathBuf::from("/b"));
    // Go back from /c to /b
    hist.go_back(PathBuf::from("/c"));
    assert!(hist.can_go_forward());
    // Push a new path -- should clear forward stack
    hist.push(PathBuf::from("/d"));
    assert!(!hist.can_go_forward());
}

#[test]
fn test_multiple_back_steps() {
    let mut hist = NavigationHistory::new();
    hist.push(PathBuf::from("/a"));
    hist.push(PathBuf::from("/b"));
    hist.push(PathBuf::from("/c"));
    // Currently at /d
    let p1 = hist.go_back(PathBuf::from("/d")).unwrap();
    assert_eq!(p1, PathBuf::from("/c"));
    let p2 = hist.go_back(PathBuf::from("/c")).unwrap();
    assert_eq!(p2, PathBuf::from("/b"));
    let p3 = hist.go_back(PathBuf::from("/b")).unwrap();
    assert_eq!(p3, PathBuf::from("/a"));
    // No more back
    assert!(!hist.can_go_back());
}

#[test]
fn test_default_is_same_as_new() {
    let hist = NavigationHistory::default();
    assert!(!hist.can_go_back());
    assert!(!hist.can_go_forward());
}

#[test]
fn test_back_forward_back_sequence() {
    let mut hist = NavigationHistory::new();
    hist.push(PathBuf::from("/a"));
    // At /b, go back to /a
    let p = hist.go_back(PathBuf::from("/b")).unwrap();
    assert_eq!(p, PathBuf::from("/a"));
    // At /a, go forward to /b
    let p = hist.go_forward(PathBuf::from("/a")).unwrap();
    assert_eq!(p, PathBuf::from("/b"));
    // At /b, go back to /a again
    let p = hist.go_back(PathBuf::from("/b")).unwrap();
    assert_eq!(p, PathBuf::from("/a"));
}
