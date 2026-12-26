# 06. Links and file types

**Build:** `name -> target`, the `-F` markers, and `-l` to follow links without looping forever.

```text
$ tree -F
./
├── bin/
│   └── run.sh*
├── broken -> nowhere
└── latest -> bin/
```

## Concepts

### lstat and stat

| | About the link itself | About what it points to |
|---|---|---|
| C | `lstat` | `stat` |
| Go | `os.Lstat` | `os.Stat` |
| Python | `os.lstat` | `os.stat` |
| Rust | `fs::symlink_metadata` | `fs::metadata` |

`fs::metadata` fails on a broken link. That isn't an error for us, just a link with no destination, so turn it into an `Option` with `.ok()`.

### Transforming an Option

```rust
let mode: Option<u32> = Some(0o755);
let text: Option<String> = mode.map(|m| format!("{m:o}")); // if present, transform
let shown: String = text.unwrap_or("none".to_string());    // or a fallback
println!("{shown}");
```

| Method | Meaning |
|---|---|
| `.map(f)` | Transform the value if present |
| `.is_some_and(f)` | Present and passes a test |
| `.unwrap_or(x)` | Value or fallback |
| `.as_ref()` | `&Option<T>` to `Option<&T>`: look inside without moving out |

You will need `.as_ref()` the first time you see "cannot move out of `entry.link` which is behind a shared reference".

### Platform-specific traits

Mode bits and inodes are Unix-only, so they live in an extension trait. The methods don't exist until you import it:

```rust
use std::fs;
use std::os::unix::fs::MetadataExt;

fn identity(path: &str) -> std::io::Result<(u64, u64)> {
    let meta = fs::metadata(path)?;
    Ok((meta.dev(), meta.ino()))
}
```

### Loop detection with HashSet

A device and inode pair identifies a directory whatever path you took. `insert` returns `false` if the value was already there:

```rust
use std::collections::HashSet;

let mut visited: HashSet<(u64, u64)> = HashSet::new();
assert!(visited.insert((1, 42)));
assert!(!visited.insert((1, 42)));
```

The C version writes its own hash table for this, in `hash.c`.

### A struct that borrows: lifetimes

Passing `config`, `totals` and `visited` through every call gets tedious. Group them:

```rust
struct Config {
    follow: bool,
}

struct Walker<'a> {
    config: &'a Config,
    errors: usize,
}

impl<'a> Walker<'a> {
    fn new(config: &'a Config) -> Self {
        Walker { config, errors: 0 }
    }
    fn fail(&mut self) {
        self.errors += 1;
    }
}

let config = Config { follow: true };
let mut walker = Walker::new(&config);
walker.fail();
println!("{} {}", walker.config.follow, walker.errors);
```

Read `'a` as: "a `Walker` can't outlive the `Config` it points to". It changes nothing at runtime. It is a promise the compiler checks. Go has no such notation because its collector keeps `Config` alive for you.

## Rules

- A link prints ` -> ` and its target exactly as stored (`fs::read_link`).
- A link to a directory counts as a directory and survives `-d`. A broken link counts as a file.
- `-F` appends `/` for directories, `*` for executables (`mode & 0o111 != 0`), `=` for sockets and `|` for fifos. For links, mark the *target*. With `-d`, omit the `/`.
- `-l` descends into links to directories. If the directory was already visited, print `  [recursive, not followed]` instead.
- Record every directory you meet as visited, including the root. Only *links* are checked: a real directory is always entered.

## Exercises

1. Move `Entry` to `src/entry.rs`. Add a `kind: FileKind` enum, a `link: Option<Link>` and an `id: (u64, u64)`. `Link` holds the target path and the target's mode, if it exists.
2. Write `Entry::read(name: String, path: &Path) -> io::Result<Entry>`. Decide what `is_dir` means for a link.
3. Print targets, then add `-F`.
4. Move the recursion into `src/walk.rs` as methods on `Walker`.
5. Add `-l` without loop detection and run it on the fixture below with `-L 6`. Then add the `HashSet`.

```sh
mkdir -p /tmp/loop/a && ln -s .. /tmp/loop/a/up
```

<details><summary>Hint: "cannot borrow `*self` as mutable because it is also borrowed as immutable"</summary>

You are holding a reference to something inside `self` while calling a `&mut self` method. Two ways out: copy the small value you need into a local first, or keep the data outside `self`. `let config = self.config;` copies the *reference*, which has its own lifetime and is no longer tied to `self`.
</details>

## Check

```sh
cargo test --test lesson_06
```

## Stretch

Remove the `'a` annotations and read the errors. Then store an owned `Config` in `Walker`. What do you gain, and what can `main` no longer do?
