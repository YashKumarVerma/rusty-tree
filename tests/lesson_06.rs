mod common;
use common::{Fixture, assert_all, sample};

fn linked(name: &str) -> Fixture {
    Fixture::new(name)
        .file("bin/run.sh", 10)
        .mode("bin/run.sh", 0o755)
        .file("notes", 1)
        .link("broken", "nowhere")
        .link("latest", "bin")
        .link("script", "bin/run.sh")
}

#[test]
fn links_show_their_target_and_are_not_followed() {
    assert_all(&linked("l06_show").run(&[]), "
.
├── bin
│   └── run.sh
├── broken -> nowhere
├── latest -> bin
├── notes
└── script -> bin/run.sh

3 directories, 4 files
");
}

#[test]
fn classify_appends_type_markers() {
    assert_all(&linked("l06_classify").run(&["-F", "--noreport"]), "
./
├── bin/
│   └── run.sh*
├── broken -> nowhere
├── latest -> bin/
├── notes
└── script -> bin/run.sh*
");
}

#[test]
fn d_keeps_links_to_directories() {
    assert_all(&linked("l06_d").run(&["-d"]), "
.
├── bin
└── latest -> bin

3 directories
");
}

#[test]
fn l_follows_links() {
    let fx = sample("l06_l").link("code", "src");
    assert_all(&fx.run(&["-l", "-L", "2"]), "
.
├── Cargo.toml
├── code -> src
│   ├── main.rs
│   └── walk.rs
├── docs
│   ├── guide.md
│   └── img
└── src
    ├── main.rs
    └── walk.rs

5 directories, 6 files
");
}

#[test]
fn l_stops_at_loops() {
    let fx = Fixture::new("l06_loop").file("a/x", 0).link("a/up", "..");
    assert_all(&fx.run(&["-l"]), "
.
└── a
    ├── up -> ..  [recursive, not followed]
    └── x

3 directories, 1 file
");
}
