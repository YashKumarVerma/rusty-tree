mod common;
use common::Fixture;

const COLORS: &str = "di=01;34:ln=01;36:ex=01;32:*.md=00;33:*.tar.gz=01;31";

fn fixture(name: &str) -> Fixture {
    Fixture::new(name)
        .file("a.tar.gz", 0)
        .file("b.md", 0)
        .file("c.txt", 0)
        .dir("dir")
        .file("run", 0)
        .mode("run", 0o755)
        .link("z", "dir")
}

#[test]
fn c_forces_color() {
    let out = fixture("l12_c").run_env(&["-C", "--noreport"], &[("LS_COLORS", COLORS)]);
    assert_eq!(out.stdout, "\
\x1b[01;34m.\x1b[0m
├── \x1b[01;31ma.tar.gz\x1b[0m
├── \x1b[00;33mb.md\x1b[0m
├── c.txt
├── \x1b[01;34mdir\x1b[0m
├── \x1b[01;32mrun\x1b[0m
└── \x1b[01;36mz\x1b[0m -> \x1b[01;34mdir\x1b[0m
");
}

#[test]
fn tree_colors_wins_over_ls_colors() {
    let env = [("LS_COLORS", COLORS), ("TREE_COLORS", "di=35")];
    let out = fixture("l12_env").run_env(&["-C"], &env);
    assert!(out.stdout.starts_with("\x1b[35m.\x1b[0m\n"), "{:?}", out.stdout);
}

#[test]
fn no_color_when_piped() {
    let out = fixture("l12_pipe").run_env(&[], &[("LS_COLORS", COLORS)]);
    assert!(!out.stdout.contains('\x1b'), "{:?}", out.stdout);
}

#[test]
fn c_beats_n() {
    let out = fixture("l12_nc").run_env(&["-n", "-C"], &[("LS_COLORS", COLORS)]);
    assert!(out.stdout.contains('\x1b'), "{:?}", out.stdout);
}
