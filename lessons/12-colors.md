# 12. Colors

**Build:** `-C`, `-n`, and automatic color on a terminal, driven by `LS_COLORS`.

## Concepts

### Parsing with iterator chains

`LS_COLORS` looks like `di=01;34:ln=01;36:*.md=00;33`:

```rust
use std::collections::HashMap;

let spec = "di=01;34:ln=01;36:junk";
let codes: HashMap<&str, &str> = spec
    .split(':')
    .filter_map(|item| item.split_once('=')) // drops items without '='
    .collect();
assert_eq!(codes.get("di"), Some(&"01;34"));
```

In Python this is a dict comprehension with a filter. The keys here are slices of `spec`: no string is copied, and `codes` can't outlive `spec`. Store `HashMap<String, String>` in your struct to avoid that tie.

### Returning a borrow from a method

```rust
use std::collections::HashMap;

struct Palette {
    codes: HashMap<String, String>,
}

impl Palette {
    fn get(&self, key: &str) -> Option<&str> {
        self.codes.get(key).map(String::as_str)
    }
}

let p = Palette { codes: HashMap::from([("di".to_string(), "34".to_string())]) };
assert_eq!(p.get("di"), Some("34"));
```

With `&self` present, the compiler assumes the result borrows from `self`. That is right here, so you write no lifetimes. `Option<&String>` to `Option<&str>` is what `.map(String::as_str)` is for.

### Chained conditions

```rust
let mode = 0o755;
let exec_color = Some("01;32");
if mode & 0o111 != 0 && let Some(code) = exec_color {
    println!("\x1b[{code}mrun\x1b[0m");
}
```

`let` inside an `&&` chain needs the 2024 edition, which `cargo init` gave you.

### Is this a terminal?

```rust
use std::io::IsTerminal;

if std::io::stdout().is_terminal() {
    println!("color is safe");
}
```

## Rules

Whether to color:

1. `-C` always colors, even with `-n`.
2. Otherwise no color if `-n` is given, `NO_COLOR` is set and non-empty, or stdout isn't a terminal.
3. The spec comes from `TREE_COLORS`, then `LS_COLORS`. If both are missing, `-C` uses a small built-in default, and without `-C` there is no color.

Which code to use:

| Entry | Key |
|---|---|
| Directory, link, fifo, socket | `di`, `ln`, `pi`, `so` |
| Block, char device | `bd`, `cd` |
| Broken link: name, target | `or`, `mi` if defined, else the normal rules |
| Executable file | `ex` |
| Other file | The **last** matching `*.ext`, else `fi` |

- Painted text is `ESC[` + code + `m` + text + `ESC[0m`. With no code, print the plain text.
- A link's name and its target are painted separately. The target uses the target's own mode.
- The `-F` marker comes after the reset, unpainted.

## Exercises

1. Create `src/color.rs` with `Palette::parse(spec: &str) -> Palette`. Keep the `*.ext` rules in a `Vec<(String, String)>`, because their order matters and a `HashMap` has none.
2. Add `fn code_for(&self, mode: u32, name: &str) -> Option<&str>`. The file type is `mode & 0o170000`: directory `0o040000`, link `0o120000`, regular file `0o100000`, fifo `0o010000`, socket `0o140000`, block `0o060000`, char `0o020000`.
3. Add `Palette::from_env(config: &Config) -> Option<Palette>`. `None` means no color, so no separate flag is needed.
4. Give the text renderer an `Option<Palette>` and paint names and targets.

<details><summary>Hint for the last matching extension</summary>

`self.extensions.iter().rev().find(|(ext, _)| name.ends_with(ext.as_str()))`
</details>

## Check

```sh
cargo test                    # everything, for the first time
cargo clippy -- -D warnings
```

Then compare with the original on something large:

```sh
cargo build --release
diff <(LC_COLLATE=C tree -ps ~/.cargo) <(./target/release/tree -ps ~/.cargo) && echo identical
```

Install it with `cargo install --path .` It lands in `~/.cargo/bin/tree`. If Homebrew's `tree` is also installed, `which -a tree` shows which one wins.

## Stretch

- Add `su`, `sg`, `st`, `ow` and `tw` for setuid, setgid, sticky and world-writable entries. See `color()` in `color.c`.
- Start `--gitignore`. You have the matcher; you need a stack of rule sets, one per directory, pushed on entry and popped on exit. Consider a value whose `Drop` does the pop.
