# 04. Count and report

**Build:** the summary line, inline errors and exit codes.

```text
.
├── locked  [error opening dir]
└── notes

2 directories, 1 file
```

## Concepts

### Mutable borrows

To let a function change your value, lend it with `&mut`:

```rust
#[derive(Debug, Default)]
struct Totals {
    dirs: usize,
    files: usize,
}

fn visit(totals: &mut Totals) {
    totals.files += 1;
}

let mut totals = Totals::default(); // all zeros
visit(&mut totals);
println!("{totals:?}");
```

This resembles passing `*Totals` in Go, with one rule added: at any moment a value has **either** many readers (`&`) **or** one writer (`&mut`).

```rust,compile_fail
let mut names = vec![String::from("a")];
let first = &names[0];
names.push(String::from("b")); // error[E0502]: already borrowed as immutable
println!("{first}");
```

`push` may move the buffer, leaving `first` dangling. C++ calls that iterator invalidation and lets you ship it. Go keeps the old array alive, so you read stale data. Rust refuses to compile it.

### Methods and derive

```rust
#[derive(Debug, Default, Clone, PartialEq)]
struct Totals {
    dirs: usize,
    files: usize,
}

impl Totals {
    fn total(&self) -> usize {
        self.dirs + self.files
    }
    fn add_file(&mut self) {
        self.files += 1;
    }
}

let mut t = Totals::default();
t.add_file();
assert_eq!(t.total(), 1);
```

`&self` and `&mut self` are Go's value-or-pointer receivers, except the signature says whether the method mutates. `derive` generates trait implementations: `Debug` gives you `{:?}`, much like Python's `@dataclass` gives you `__repr__`.

### Handle the error or pass it on

One unreadable directory must not stop the walk, so `?` is wrong inside the recursion. Use `match`, print the error on that line and carry on. Use `?` only when the caller should decide.

### Exit codes

```rust
use std::process::ExitCode;

fn main() -> ExitCode {
    let errors = 0;
    if errors > 0 { ExitCode::from(2) } else { ExitCode::SUCCESS }
}
```

Prefer this to `std::process::exit`, which skips destructors. That matters in lesson 11, where a destructor flushes your output.

## What real `tree` does

- The root counts as a directory, but only if something is listed inside it.
- An empty *sub*directory still counts.
- `1 directory`, `1 file`, otherwise plural. That includes `0 directories`.
- A failed directory prints two spaces and `[error opening dir]` after its name.
- Any such failure makes the exit code 2. The walk continues and the report still prints.

## Exercises

1. Add `Totals` with `dirs`, `files` and `errors`. Thread `&mut Totals` through `print_tree`.
2. Handle a failed `list` with `match`, both for roots and for subdirectories. The error goes on the same line as the name, so call `list` *before* you print the newline.
3. Print a blank line and then the report.
4. Return exit code 2 if there were errors.
5. `print_tree` no longer needs to return `io::Result<()>`. Remove it and see what gets simpler.

<details><summary>Hint for 2</summary>

`print!` writes without a newline. Each `match` arm can then finish the line its own way.
</details>

## Check

```sh
cargo test --test lesson_04
```

## Stretch

Implement `std::ops::AddAssign` for `Totals`, so each recursive call returns its own `Totals` and the caller writes `totals += sub;`. That is how the C code does it. Which version reads better to you?
