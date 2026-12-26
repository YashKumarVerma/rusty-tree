# 05. Options

**Build:** `-a -d -f -i -L N --noreport --`, clustered flags such as `-adL1`, and proper error messages.

## Concepts

### Enums carry data

Go fakes enums with `iota`. Python's `Enum` has fixed members. A Rust variant can hold different data each time:

```rust
#[derive(Debug, PartialEq)]
enum ArgError {
    UnknownShort(char),
    UnknownLong(String),
    MissingValue(String),
    InvalidLevel,
}

fn describe(e: &ArgError) -> String {
    match e {
        ArgError::UnknownShort(c) => format!("unknown flag {c}"),
        ArgError::UnknownLong(s) => format!("unknown option {s}"),
        ArgError::MissingValue(s) => format!("{s} needs a value"),
        ArgError::InvalidLevel => "bad level".to_string(),
    }
}

println!("{}", describe(&ArgError::UnknownShort('z')));
```

Delete one arm and it stops compiling. That is the payoff: add a variant later, and the compiler lists every place that must handle it.

### Traits, first contact

A trait is an interface. Go satisfies interfaces implicitly; Rust wants an explicit `impl`. `Display` is Go's `Stringer` or Python's `__str__`:

```rust
use std::fmt;

struct Level(usize);

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "level {}", self.0)
    }
}

println!("{}", Level(3));
```

### Modules

Create `src/args.rs`, then declare it in `main.rs` with `mod args;`. A file does nothing until some `mod` line names it. Everything is private unless marked `pub`, including struct fields. In Go terms, `pub` replaces the capital letter.

### Optional values in a struct

"No depth limit" is `None`. The C code uses `Level = -1`.

```rust
let max_depth: Option<usize> = Some(2);
let depth = 2;
if max_depth.is_some_and(|max| depth >= max) {
    println!("stop here");
}
```

### Pulling values out of an iterator

`-L 2` needs the *next* argument while you are already looping. A `for` loop owns its iterator, so use `while let`:

```rust
let args = ["-L", "2", "src"];
let mut iter = args.iter();
while let Some(arg) = iter.next() {
    if *arg == "-L" {
        let value = iter.next();
        println!("level is {value:?}");
    } else {
        println!("root {arg}");
    }
}
```

## Exact messages

Errors go to stderr as `tree: <message>`, with exit code 1 and nothing on stdout.

| Input | Message |
|---|---|
| `-z` | ``Invalid argument -`z'.`` |
| `--bogus` | ``Invalid argument `--bogus'.`` |
| `-L` | `Missing argument to -L option.` |
| `-L 0`, `-L abc` | `Invalid level, must be greater than 0.` |

## Exercises

1. In `src/args.rs`, define `pub struct Config` and `pub enum ArgError`. Implement `Display` for the error.
2. Write `pub fn parse(args: &[String]) -> Result<Config, ArgError>`. Start with single flags. Taking a slice instead of reading `env::args()` inside makes it testable.
3. Handle clusters by looping over `arg[1..].chars()`.
4. Handle `-L 2` and `-L2`. Parse with `text.parse::<usize>()`, which returns a `Result`.
5. After `--`, treat everything as a root.
6. Pass `&Config` down the walk and apply each flag:
   - `-a` keeps dotfiles.
   - `-d` drops files, and the report becomes `4 directories` with no file count.
   - `-f` prints `entry.path` instead of `entry.name`. Remove trailing slashes from the root first, unless it is `/`.
   - `-i` prints no prefix or branch.
   - `-L n` stops descending. The root's children are depth 1.
7. Add a unit test in the same file:

```rust
#[cfg(test)]
mod tests {
    #[test]
    fn parses_numbers() {
        assert_eq!("2".parse::<usize>(), Ok(2));
        assert!("x".parse::<usize>().is_err());
    }
}
```

<details><summary>Hint for 1: defaults</summary>

`#[derive(Default)]` makes every bool `false`. Either name fields so `false` is the normal case (`no_report`), or write `impl Default` by hand.
</details>

<details><summary>Hint for 4: digits attached to the flag</summary>

Keep `let mut chars = arg[1..].chars();`. `chars.as_str()` gives you the unread remainder. After taking the digits, assign `chars = rest[digits..].chars();` to continue with the flags that follow.
</details>

## Check

```sh
cargo test --test lesson_05
cargo test --bin tree      # your own unit tests
```

## Stretch

Print a usage summary to stderr after an unknown option, as the original does. Then add `--help`, which prints it to stdout and exits 0.
