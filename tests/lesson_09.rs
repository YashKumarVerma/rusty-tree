mod common;
use common::{Fixture, assert_all, sample};

#[test]
fn p_keeps_matching_files_and_all_directories() {
    assert_all(&sample("l09_p").run(&["-P", "*.rs"]), "
.
├── docs
│   └── img
└── src
    ├── main.rs
    └── walk.rs

4 directories, 2 files
");
}

#[test]
fn i_removes_files_and_directories() {
    assert_all(&sample("l09_i").run(&["-I", "docs", "-I", "*.toml"]), "
.
└── src
    ├── main.rs
    └── walk.rs

2 directories, 2 files
");
}

#[track_caller]
fn matches(test: &str, pattern: &str, expected: &[&str]) {
    let fx = Fixture::new(test)
        .file("a1.c", 0)
        .file("a2.h", 0)
        .file("b1.c", 0)
        .file("ab", 0)
        .file("a", 0);
    let out = fx.run(&["-i", "--noreport", "-P", pattern]);
    let got: Vec<&str> = out.stdout.lines().skip(1).collect();
    assert_eq!(got, expected, "pattern: {pattern}");
}

#[test]
fn wildcards() {
    matches("l09_star", "a*", &["a", "a1.c", "a2.h", "ab"]);
    matches("l09_middle", "*1*", &["a1.c", "b1.c"]);
    matches("l09_question", "a?", &["ab"]);
    matches("l09_literal", "a", &["a"]);
}

#[test]
fn character_classes() {
    matches("l09_class", "a[12].*", &["a1.c", "a2.h"]);
    matches("l09_range", "[b-z]*", &["b1.c"]);
    matches("l09_negated", "[^a]*", &["b1.c"]);
}

#[test]
fn alternatives() {
    matches("l09_bar", "*.h|b*", &["a2.h", "b1.c"]);
}
