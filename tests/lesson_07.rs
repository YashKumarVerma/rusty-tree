mod common;
use common::{Fixture, assert_tree};

fn sized(name: &str) -> Fixture {
    Fixture::new(name)
        .file("d/big", 1_500_000)
        .file("d/exact", 1024)
        .file("d/mid", 15_000)
        .file("d/small", 7)
        .mode("d/small", 0o640)
        .mode("d/big", 0o4755)
        .mode("d", 0o755)
}

/// The size of a directory depends on the filesystem, so skip the root line.
fn children(stdout: &str) -> String {
    stdout.lines().skip(1).take(4).collect::<Vec<_>>().join("\n")
}

#[test]
fn p_prints_permissions() {
    assert_tree(&sized("l07_p").run(&["-p", "d"]), "
[drwxr-xr-x]  d
├── [-rwsr-xr-x]  big
├── [-rw-r--r--]  exact
├── [-rw-r--r--]  mid
└── [-rw-r-----]  small
");
}

#[test]
fn p_marks_links() {
    let fx = Fixture::new("l07_link").link("l", "nowhere");
    let out = fx.run(&["-p"]);
    assert!(out.stdout.contains("└── [l"), "{}", out.stdout);
}

#[test]
fn s_prints_bytes() {
    assert_eq!(children(&sized("l07_s").run(&["-s", "d"]).stdout), "\
├── [    1500000]  big
├── [       1024]  exact
├── [      15000]  mid
└── [          7]  small");
}

#[test]
fn h_uses_powers_of_1024() {
    assert_eq!(children(&sized("l07_h").run(&["-h", "d"]).stdout), "\
├── [1.4M]  big
├── [1.0K]  exact
├── [ 15K]  mid
└── [   7]  small");
}

#[test]
fn si_uses_powers_of_1000() {
    assert_eq!(children(&sized("l07_si").run(&["--si", "d"]).stdout), "\
├── [1.5M]  big
├── [1.0k]  exact
├── [ 15k]  mid
└── [   7]  small");
}

#[test]
fn columns_combine_in_a_fixed_order() {
    let out = sized("l07_ps").run(&["-sp", "d"]);
    assert!(out.stdout.contains("└── [-rw-r-----           7]  small"), "{}", out.stdout);
}
