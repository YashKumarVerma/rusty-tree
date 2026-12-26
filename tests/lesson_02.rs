mod common;
use common::{Fixture, sample};

/// Each listed name's position in the output. Ignores any drawing characters,
/// so these tests still pass after lesson 3.
fn line_of(stdout: &str, name: &str) -> Option<usize> {
    stdout.lines().position(|l| l.ends_with(name))
}

#[test]
fn lists_the_entries_of_a_directory() {
    let out = sample("l02_list").run(&[]);
    for name in ["Cargo.toml", "docs", "src"] {
        assert!(line_of(&out.stdout, name).is_some(), "{name} missing from:\n{}", out.stdout);
    }
}

#[test]
fn entries_are_sorted() {
    let fx = Fixture::new("l02_sort").file("c", 0).file("a", 0).file("B", 0).file("d", 0);
    let out = fx.run(&[]);
    let order: Vec<_> = ["B", "a", "c", "d"].iter().map(|n| line_of(&out.stdout, n)).collect();
    assert!(order.iter().all(Option::is_some), "missing entries in:\n{}", out.stdout);
    assert!(order.is_sorted(), "wrong order (uppercase sorts first):\n{}", out.stdout);
}

#[test]
fn hidden_files_are_skipped() {
    let out = sample("l02_hidden").run(&[]);
    assert!(line_of(&out.stdout, ".env").is_none(), "{}", out.stdout);
    assert!(line_of(&out.stdout, ".hidden").is_none(), "{}", out.stdout);
}

#[test]
fn a_missing_directory_does_not_panic() {
    let out = Fixture::new("l02_missing").run(&["nope"]);
    assert!(!out.stderr.contains("panicked"), "{}", out.stderr);
    assert_ne!(out.code, 0);
}
