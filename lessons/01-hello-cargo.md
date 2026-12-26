# 01. Hello, cargo

**Build:** `tree a b` prints `a` and `b`. With no arguments it prints `.`

## Set up

From the repo root:

```sh
cargo init --name tree
cargo run
```

The name matters, because the tests look for a binary called `tree`. `Cargo.toml` is your `go.mod`, and `src/main.rs` holds `main`.

| Task | Go | Rust |
|---|---|---|
| Build and run | `go run . x` | `cargo run -- x` |
| Type-check only | `go vet` | `cargo check` |
| Lint | `staticcheck` | `cargo clippy` |
| Format | `gofmt` | `cargo fmt` |

Arguments after `--` go to your program, not to cargo.

## Concepts

### Variables are immutable by default

```rust
let depth = 1;          // type inferred: i32
let mut count = 0;      // must opt in to mutation
count += depth;
println!("{count}");
```

Go's `:=` always gives you a mutable variable. Here the compiler rejects this:

```rust,compile_fail
let count = 0;
count += 1; // error[E0384]: cannot assign twice to immutable variable
```

### Two string types

- `String` owns heap memory and can grow. It is close to a C++ `std::string`.
- `&str` is a borrowed view: a pointer and a length into someone else's bytes. A Go `string` has the same layout, but Rust also checks that the owner outlives the view.

String literals are `&str`. Convert with `.to_string()`.

```rust
let literal: &str = ".";
let owned: String = literal.to_string();
let view: &str = &owned; // borrow it back
println!("{literal} {owned} {view}");
```

Rule of thumb: store `String` in structs, take `&str` in function parameters.

### Vec, and collecting an iterator

`Vec<T>` is a Go slice with `append`, or a Python list with one element type.

```rust
let args: Vec<String> = std::env::args().skip(1).collect();
println!("{} arguments", args.len());
```

`std::env::args()` is a lazy iterator, like a Python generator. `collect()` runs it. The type annotation is needed because `collect` can build many container types.

### Loops and borrowing, first contact

```rust
let names = vec!["a".to_string(), "b".to_string()];
for name in &names {
    println!("{name}");
}
println!("still usable: {}", names.len());
```

Drop the `&` and the loop *consumes* the vector:

```rust,compile_fail
let names = vec!["a".to_string(), "b".to_string()];
for name in names {
    println!("{name}");
}
println!("{}", names.len()); // error[E0382]: borrow of moved value
```

Go and Python have no equivalent. Lesson 3 covers why. For now, loop over `&names`.

## Exercises

1. Trigger both compile errors above in your own file and read the full messages.
2. Collect the arguments into a `Vec<String>` named `roots`, skipping the program name.
3. If `roots` is empty, push `"."`. Which keyword does `roots` need now?
4. Print each root on its own line.

<details><summary>Hint for 3</summary>

`vec.is_empty()`, `vec.push(...)`, and `let mut`. `"."` is a `&str`, but the vector holds `String`.
</details>

## Check

```sh
cargo test --test lesson_01
```

## Stretch

Write `fn roots_or_default(args: Vec<String>) -> Vec<String>`. The last expression without a semicolon is the return value. Add a semicolon to it and see what the compiler says.
