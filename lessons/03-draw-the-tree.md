# 03. Draw the tree

**Build:** the thing people picture when they hear `tree`.

```text
.
├── Cargo.toml
├── docs
│   ├── guide.md
│   └── img
│       └── logo.png
└── src
    └── main.rs
```

This lesson has the most important idea in Rust: ownership. Take your time.

## Concepts

### Structs

```rust
use std::path::PathBuf;

struct Entry {
    name: String,
    path: PathBuf,
    is_dir: bool,
}

let e = Entry { name: "src".to_string(), path: PathBuf::from("./src"), is_dir: true };
println!("{} {} {}", e.name, e.path.display(), e.is_dir);
```

`PathBuf` is to `Path` what `String` is to `str`: the owned one and the borrowed one. Take `&Path` in parameters.

### Ownership in three rules

1. Every value has exactly one owner.
2. Assigning or passing a value *moves* it to a new owner.
3. When the owner goes out of scope, the value is freed.

```rust,compile_fail
let a = String::from("src");
let b = a;          // moved, not copied
println!("{a}");    // error[E0382]: borrow of moved value: `a`
```

In Go or Python, `a` and `b` would share the string and a garbage collector would clean up later. In C++, `b = a` would copy. Rust moves: no copy, no collector, no double free. It is C++ `std::move` by default, with the compiler rejecting use after move.

Small plain values such as `i32`, `bool` and `char` are `Copy`, so they are copied and stay usable.

### Borrowing

Lend a value with `&` when the function only needs to look:

```rust
fn shout(name: &str) -> String {
    name.to_uppercase()
}

let name = String::from("src");
let loud = shout(&name);
println!("{name} {loud}"); // name is still ours
```

### Slices

`&[Entry]` is a borrowed view of consecutive entries. `&vec` converts to it automatically. Prefer it to `&Vec<Entry>` in parameters, for the same reason you prefer `&str` to `&String`.

### Which connector goes where

Each line is a **prefix** inherited from the ancestors, plus a **branch** for this entry.

| Entry is | Branch | Children's prefix grows by |
|---|---|---|
| Not last | `├── ` | `│   ` |
| Last | `└── ` | 4 spaces |

The C code keeps a global `dirs[]` array recording which ancestors have more siblings, then rebuilds the prefix on every line. Passing a `prefix: &str` down the recursion does the same without global state.

**Watch out:** real `tree` prints `│` + two *non-breaking* spaces + one normal space. In Rust: `"│\u{a0}\u{a0} "`. It looks identical and fails a byte comparison. The other three strings use normal spaces.

## Exercises

1. Define `Entry` and change `list` to `fn list(dir: &Path) -> io::Result<Vec<Entry>>`. Get `is_dir` from `item.file_type()?.is_dir()` and the path from `item.path()`.
2. `names.sort()` no longer compiles. Use `entries.sort_by(|a, b| a.name.cmp(&b.name))`. Lesson 8 explains the closure.
3. Write `fn print_tree(entries: &[Entry], prefix: &str) -> io::Result<()>`. Print each entry, and recurse into directories with a longer prefix.
4. Predict the output for a directory whose *last* child has children. Then run it.
5. Change `print_tree` to take `Vec<Entry>` instead of `&[Entry]`. Which callers break, and why?

<details><summary>Hint: finding the last entry</summary>

`for (i, e) in entries.iter().enumerate()` is Python's `enumerate`. Then `let last = i + 1 == entries.len();`
</details>

<details><summary>Hint: choosing two strings at once</summary>

`if` is an expression, so it can return a tuple:

```rust
let last = true;
let (branch, below) = if last { ("└── ", "    ") } else { ("├── ", "│\u{a0}\u{a0} ") };
println!("{branch}{below}");
```

Build the child prefix with `format!("{prefix}{below}")` and pass `&` of that.
</details>

## Check

```sh
cargo test --test lesson_03
```

## Stretch

`format!` allocates a new `String` per directory. Rewrite with one `&mut String`: push before recursing, `truncate` to the old length after. Then decide if it was worth it.
