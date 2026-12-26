mod common;
use common::{Fixture, assert_tree, sample};

#[test]
fn draws_a_nested_tree() {
    let out = sample("l03_nested").run(&[]);
    assert_tree(&out, "
.
├── Cargo.toml
├── docs
│   ├── guide.md
│   └── img
│       └── logo.png
└── src
    ├── main.rs
    └── walk.rs
");
}

#[test]
fn draws_deep_nesting_under_a_last_child() {
    let fx = Fixture::new("l03_deep").file("a/b/c/d", 0).file("a/b/e", 0);
    assert_tree(&fx.run(&["a"]), "
a
└── b
    ├── c
    │   └── d
    └── e
");
}

#[test]
fn uses_non_breaking_spaces_after_the_bar() {
    let out = sample("l03_nbsp").run(&[]);
    assert!(out.stdout.contains("│\u{a0}\u{a0} └── img"), "{:?}", out.stdout);
}
