mod common;
use common::{Fixture, assert_all, assert_tree, sample};
use std::fs;

#[test]
fn prints_the_report() {
    let out = sample("l04_report").run(&[]);
    assert!(out.stdout.ends_with("\n\n4 directories, 5 files\n"), "{}", out.stdout);
    assert_eq!(out.code, 0);
}

#[test]
fn singular_forms() {
    let fx = Fixture::new("l04_singular").file("only", 0);
    assert_all(&fx.run(&[]), "
.
└── only

1 directory, 1 file
");
}

#[test]
fn an_empty_root_is_not_counted() {
    let fx = Fixture::new("l04_empty");
    assert_all(&fx.run(&[]), "
.

0 directories, 0 files
");
}

#[test]
fn an_empty_subdirectory_is_counted() {
    let fx = Fixture::new("l04_emptysub").dir("sub");
    assert_all(&fx.run(&[]), "
.
└── sub

2 directories, 0 files
");
}

#[test]
fn totals_cover_all_roots() {
    let out = sample("l04_roots").run(&["docs", "src"]);
    assert!(out.stdout.ends_with("\n\n3 directories, 4 files\n"), "{}", out.stdout);
}

#[test]
fn missing_root_is_reported_inline_and_exits_2() {
    let out = Fixture::new("l04_missing").run(&["nope"]);
    assert_all(&out, "
nope  [error opening dir]

0 directories, 0 files
");
    assert_eq!(out.code, 2);
}

#[test]
fn unreadable_directory_does_not_stop_the_walk() {
    let fx = Fixture::new("l04_locked").file("a/x", 0).file("b", 0).mode("a", 0o000);
    if fs::read_dir(fx.root.join("a")).is_ok() {
        return; // running as root, permissions don't apply
    }
    let out = fx.run(&[]);
    let fx = fx.mode("a", 0o755); // so cleanup can delete it
    drop(fx);
    assert_tree(&out, "
.
├── a  [error opening dir]
└── b

2 directories, 1 file
");
    assert_eq!(out.code, 2);
}
