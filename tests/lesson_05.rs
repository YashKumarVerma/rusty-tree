mod common;
use common::{assert_all, assert_tree, sample};

#[test]
fn a_shows_hidden_files() {
    let out = sample("l05_a").run(&["-a"]);
    assert_tree(&out, "
.
├── .env
├── .hidden
│   └── secret
├── Cargo.toml
");
}

#[test]
fn d_lists_only_directories() {
    assert_all(&sample("l05_d").run(&["-d"]), "
.
├── docs
│   └── img
└── src

4 directories
");
}

#[test]
fn level_as_separate_argument() {
    assert_all(&sample("l05_l1").run(&["-L", "1"]), "
.
├── Cargo.toml
├── docs
└── src

3 directories, 1 file
");
}

#[test]
fn level_attached_and_clustered_flags() {
    let fx = sample("l05_cluster");
    let spelled_out = fx.run(&["-a", "-d", "-L", "1"]).stdout;
    assert!(spelled_out.contains(".hidden"), "{spelled_out}");
    assert_eq!(fx.run(&["-adL1"]).stdout, spelled_out);
}

#[test]
fn f_prints_full_paths() {
    assert_tree(&sample("l05_f").run(&["-f", "docs"]), "
docs
├── docs/guide.md
└── docs/img
    └── docs/img/logo.png
");
}

#[test]
fn i_drops_the_indentation() {
    assert_tree(&sample("l05_i").run(&["-i", "src"]), "src\nmain.rs\nwalk.rs\n");
}

#[test]
fn noreport_drops_the_summary() {
    assert_all(&sample("l05_noreport").run(&["--noreport", "src"]), "
src
├── main.rs
└── walk.rs
");
}

#[test]
fn double_dash_ends_the_options() {
    let fx = sample("l05_dashes").file("-d/x", 0);
    assert_tree(&fx.run(&["--", "-d"]), "-d\n└── x\n");
}

#[test]
fn bad_input_exits_1_with_a_message() {
    let fx = sample("l05_bad");
    for (args, message) in [
        (vec!["-z"], "tree: Invalid argument -`z'."),
        (vec!["--bogus"], "tree: Invalid argument `--bogus'."),
        (vec!["-L"], "tree: Missing argument to -L option."),
        (vec!["-L", "0"], "tree: Invalid level, must be greater than 0."),
        (vec!["-L", "abc"], "tree: Invalid level, must be greater than 0."),
    ] {
        let out = fx.run(&args);
        assert_eq!(out.stderr.lines().next(), Some(message), "args: {args:?}");
        assert_eq!(out.stdout, "", "errors belong on stderr, args: {args:?}");
        assert_eq!(out.code, 1, "args: {args:?}");
    }
}
