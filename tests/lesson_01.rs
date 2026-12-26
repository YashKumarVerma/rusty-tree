mod common;
use common::Fixture;

#[test]
fn prints_dot_when_no_argument_is_given() {
    let fx = Fixture::new("l01_default");
    let out = fx.run(&[]);
    assert_eq!(out.stdout.lines().next(), Some("."));
}

#[test]
fn prints_the_directory_it_was_given() {
    let fx = Fixture::new("l01_one").dir("photos");
    let out = fx.run(&["photos"]);
    assert_eq!(out.stdout.lines().next(), Some("photos"));
}

#[test]
fn prints_every_directory_in_order() {
    let fx = Fixture::new("l01_many").dir("b").dir("a");
    let out = fx.run(&["b", "a"]);
    let names: Vec<&str> = out.stdout.lines().filter(|l| *l == "a" || *l == "b").collect();
    assert_eq!(names, ["b", "a"]);
}
