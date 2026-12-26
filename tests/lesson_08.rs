mod common;
use common::Fixture;

fn files(name: &str) -> Fixture {
    Fixture::new(name)
        .file("v10", 5)
        .file("v2", 50)
        .file("v1", 500)
        .file("m/x", 1)
        .mtime("v10", 1_000_000)
        .mtime("v2", 3_000_000)
        .mtime("v1", 2_000_000)
}

#[track_caller]
fn check(test: &str, args: &[&str], expected: &[&str]) {
    let mut all = vec!["-i", "--noreport", "-L", "1"];
    all.extend(args);
    let out = files(test).run(&all);
    let got: Vec<&str> = out.stdout.lines().skip(1).collect();
    assert_eq!(got, expected, "args: {args:?}, stderr: {}", out.stderr);
}

#[test]
fn default_is_by_name() {
    check("l08_name", &[], &["m", "v1", "v10", "v2"]);
}

#[test]
fn r_reverses() {
    check("l08_r", &["-r"], &["v2", "v10", "v1", "m"]);
}

#[test]
fn v_sorts_numbers_naturally() {
    check("l08_v", &["-v"], &["m", "v1", "v2", "v10"]);
}

#[test]
fn t_sorts_oldest_first() {
    // The directory was created just now, so it is the newest.
    check("l08_t", &["-t"], &["v10", "v1", "v2", "m"]);
}

#[test]
fn sort_by_size_is_largest_first() {
    let fx = Fixture::new("l08_size").file("a", 1).file("b", 300).file("c", 20).file("d", 20);
    let out = fx.run(&["-i", "--noreport", "--sort=size"]);
    assert_eq!(out.stdout, ".\nb\nc\nd\na\n");
}

#[test]
fn dirsfirst_and_filesfirst() {
    check("l08_df", &["--dirsfirst"], &["m", "v1", "v10", "v2"]);
    check("l08_ff", &["--filesfirst"], &["v1", "v10", "v2", "m"]);
}

#[test]
fn reverse_does_not_flip_the_grouping() {
    check("l08_dfr", &["--dirsfirst", "-r"], &["m", "v2", "v10", "v1"]);
}

#[test]
fn unknown_sort_is_an_error() {
    let out = files("l08_bad").run(&["--sort=colour"]);
    assert!(out.stderr.starts_with("tree: Sort type 'colour' not valid"), "{}", out.stderr);
    assert_eq!(out.code, 1);
}
