mod common;
use common::{assert_all, sample};
use std::fs;

#[test]
fn prune_removes_empty_directories() {
    let fx = sample("l10_prune").dir("empty/nested/deeper");
    assert_all(&fx.run(&["--prune", "-L", "2"]), "
.
├── Cargo.toml
├── docs
│   └── guide.md
└── src
    ├── main.rs
    └── walk.rs

3 directories, 4 files
");
}

#[test]
fn prune_works_with_patterns() {
    assert_all(&sample("l10_prune_p").run(&["-P", "*.png", "--prune"]), "
.
└── docs
    └── img
        └── logo.png

3 directories, 1 file
");
}

#[test]
fn du_adds_up_contents() {
    let fx = sample("l10_du");
    // Directories contribute their own size too, and that varies by filesystem.
    let own = |p: &str| fs::symlink_metadata(fx.root.join(p)).unwrap().len();
    let docs = own("docs") + own("docs/img") + 2048 + 5000;
    let total = own(".") + own("Cargo.toml") + docs + own("src") + 340;

    let out = fx.run(&["--du"]);
    assert!(out.stdout.contains(&format!("├── [{docs:>11}]  docs\n")), "{}", out.stdout);
    assert!(out.stdout.starts_with(&format!("[{total:>11}]  .\n")), "{}", out.stdout);
    let report = format!("\n\n {total:>11} bytes used in 4 directories, 5 files\n");
    assert!(out.stdout.ends_with(&report), "want {report:?} in:\n{}", out.stdout);
}

#[test]
fn du_feeds_the_size_sort() {
    let out = sample("l10_du_sort").run(&["--du", "--sort=size", "-L", "2", "-i", "--noreport"]);
    let names: Vec<&str> = out.stdout.lines().filter_map(|l| l.split("  ").last()).collect();
    assert_eq!(names[..2], [".", "docs"], "{}", out.stdout);
}
