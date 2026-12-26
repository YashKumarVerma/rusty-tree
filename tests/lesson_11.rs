mod common;
use common::{Fixture, assert_all, sample};

#[test]
fn json_tree() {
    let fx = sample("l11_json").link("latest", "src");
    assert_all(&fx.run(&["-J"]), r#"
[
    {"type":"directory","name":".","contents":[
        {"type":"file","name":"Cargo.toml"},
        {"type":"directory","name":"docs","contents":[
            {"type":"file","name":"guide.md"},
            {"type":"directory","name":"img","contents":[
                {"type":"file","name":"logo.png"}
            ]}
        ]},
        {"type":"link","name":"latest","target":"src"},
        {"type":"directory","name":"src","contents":[
            {"type":"file","name":"main.rs"},
            {"type":"file","name":"walk.rs"}
        ]}
    ]}
,    {"type":"report","directories":5,"files":5}
]
"#);
}

#[test]
fn json_separates_several_roots() {
    let fx = Fixture::new("l11_roots").file("a/x", 0).file("b/y", 0);
    assert_all(&fx.run(&["-J", "--noreport", "a", "b"]), r#"
[
    {"type":"directory","name":"a","contents":[
        {"type":"file","name":"x"}
    ]},
    {"type":"directory","name":"b","contents":[
        {"type":"file","name":"y"}
    ]}

]
"#);
}

#[test]
fn json_escapes_strings() {
    let fx = Fixture::new("l11_escape").file("say \"hi\"\\\n", 0);
    let out = fx.run(&["-J"]);
    assert!(out.stdout.contains(r#""name":"say \"hi\"\\\n""#), "{}", out.stdout);
}

#[test]
fn text_output_is_unchanged() {
    assert_all(&sample("l11_text").run(&["src"]), "
src
├── main.rs
└── walk.rs

1 directory, 2 files
");
}

#[test]
fn o_writes_to_a_file() {
    let fx = sample("l11_o");
    let direct = fx.run(&["src"]).stdout;
    let out = fx.run(&["-o", "out.txt", "src"]);
    assert_eq!(out.stdout, "");
    assert_eq!(std::fs::read_to_string(fx.root.join("out.txt")).unwrap(), direct);
}
