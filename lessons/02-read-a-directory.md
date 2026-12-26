# 02. Read a directory

**Build:** print each root followed by its entries, sorted, without dotfiles.

```text
$ cargo run -- src
src
main.rs
```

## Concepts

### Errors are values, and you can't ignore them

Go returns `(value, err)` and trusts you to check. Rust returns one value that is *either* a success or an error:

```rust
use std::fs;

match fs::read_to_string("Cargo.toml") {
    Ok(text) => println!("{} bytes", text.len()),
    Err(e) => println!("failed: {e}"),
}
```

You can't reach `text` without handling `Err`. `Result<T, E>` is an ordinary enum with two variants, `Ok(T)` and `Err(E)`.

### `?` is `if err != nil { return err }`

```go
data, err := os.ReadFile(path)
if err != nil {
    return 0, err
}
return len(data), nil
```

```rust
use std::{fs, io};

fn size(path: &str) -> io::Result<usize> {
    let data = fs::read(path)?;
    Ok(data.len())
}
```

`io::Result<usize>` is short for `Result<usize, io::Error>`. `?` only works inside a function that returns a compatible type. `main` can return one too: `fn main() -> io::Result<()>`. The `()` is the empty tuple, Rust's "nothing here".

### `Option` replaces nil and None

```rust
let names = vec!["a", "b"];
let first: Option<&&str> = names.first();
if let Some(name) = first {
    println!("{name}");
}
```

`if let` is a `match` where you care about one case. There is no nil dereference, because the type forces the check.

### Reading a directory fails in two places

```rust
use std::{fs, io};

fn count(dir: &str) -> io::Result<usize> {
    let mut n = 0;
    for entry in fs::read_dir(dir)? { // opening can fail
        let _entry = entry?;          // so can each step
        n += 1;
    }
    Ok(n)
}
```

Unlike Go's `os.ReadDir`, `fs::read_dir` does not sort. It also never returns `.` and `..`, which the C version has to skip by hand.

### File names aren't always UTF-8

`entry.file_name()` returns an `OsString`, since Unix names can be any bytes except `/` and NUL. Go hides this and Python uses surrogate escapes. Rust makes you choose:

```rust
use std::ffi::OsString;

let raw = OsString::from("notes.txt");
let name: String = raw.to_string_lossy().into_owned();
println!("{name}");
```

`to_string_lossy` replaces invalid bytes with `�`. That is good enough for display. Never use the lossy name to open the file again.

## Exercises

1. Write `fn list(dir: &str) -> io::Result<Vec<String>>` that returns every entry name.
2. Skip names starting with `.` using `starts_with`.
3. Sort before returning: `names.sort()`. Uppercase sorts before lowercase because it compares bytes.
4. Change `main` to return `io::Result<()>` and call `list(root)?` for each root.
5. Run it on a directory that doesn't exist. Then swap `?` for `.unwrap()` and compare the two failures.

<details><summary>Hint for 1</summary>

Start with `let mut names = Vec::new();`. You don't need a type annotation: the compiler infers `Vec<String>` from the return type.
</details>

## Check

```sh
cargo test --test lesson_02
```

## Stretch

Rewrite the loop as `.filter_map(...)`, then as `.map(...).collect::<Result<Vec<_>, _>>()?`. The first drops errors silently. The second stops at the first error. Decide which you prefer here.
