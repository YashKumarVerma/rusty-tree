# 07. Metadata columns

**Build:** `-p` permissions, `-s` bytes, `-h` and `--si` readable sizes.

```text
[drwxr-xr-x]  d
├── [-rwsr-xr-x]  big
└── [-rw-r-----]  small
```

## Concepts

### Integers don't convert themselves

Like Go, unlike C: mixing integer types is a compile error.

```rust
let size: u64 = 1500;
let base: u32 = 1024;
let big = size / u64::from(base);   // lossless, always safe
let ratio = size as f64 / 1024.0;   // `as` may lose precision or truncate
let small = u8::try_from(size);     // checked: Err, since 1500 > 255
println!("{big} {ratio:.1} {small:?}");
```

Use `from` when it exists, `try_from` when it might not fit, and `as` when you accept the loss. Overflow panics in debug builds and wraps in release builds.

### Bits

The mode packs permissions into the low 12 bits. Octal literals are written `0o755`:

```rust
let mode: u32 = 0o4750;
let owner = (mode >> 6) & 0o7;
let setuid = mode & 0o4000 != 0;
println!("{owner:o} {setuid}");
```

In C, `mode & 0o4000 != 0` would parse as `mode & (0o4000 != 0)`. Rust binds `&` tighter than `!=`, so it means what it says.

### Matching on a tuple

This replaces nested ifs, and the compiler checks that all four cases exist:

```rust
let (special, exec) = (true, false);
let c = match (special, exec) {
    (true, true) => 's',
    (true, false) => 'S',
    (false, true) => 'x',
    (false, false) => '-',
};
println!("{c}");
```

### Formatting

| Want | C or Go | Rust |
|---|---|---|
| Right-align to 11 | `%11d` | `{:>11}` |
| One decimal, width 3 | `%3.1f` | `{:>3.1}` |
| Octal | `%o` | `{:o}` |

## Rules

- All columns share one pair of brackets, separated by a space, with permissions before size. Two spaces follow the `]`. The root gets a column too.
- Permissions: a type letter (`-dlpsbc`), then `rwx` three times. Setuid and setgid replace the owner's and group's `x` with `s`, and the sticky bit replaces the last `x` with `t`. Uppercase means the special bit is set but `x` isn't.
- `-s` right-aligns bytes to width 11. `-h` and `--si` imply `-s`.
- Readable sizes:
  1. Base is 1024 with units `BKMGTPEZY`, or 1000 with units `dkMGTPEZY` for `--si`.
  2. Below the base, print the plain number in width 4.
  3. Otherwise set the unit index to 1. While `size >= base * base`, divide by `base` (integer division) and move up one unit.
  4. The value is `size / base` as a float. If `(size + 52) / base >= 10` in integers, print it with no decimals, else with one. Pad to width 3 and add the unit.

**Watch out:** the C code divides as `float`, not `double`. Use `f32`. With `f64`, 4450 bytes under `--si` prints as `4.5k` where real `tree` prints `4.4k`.

## Exercises

1. Create `src/meta.rs` with `pub fn permissions(kind: FileKind, mode: u32) -> String`. Write unit tests *first*: `0o755`, `0o4755`, `0o4644`, `0o1777`.
2. Add `pub fn size(bytes: u64, config: &Config) -> String`. Test 7, 1023, 1024, 15_000 and 1_500_000.
3. Add `pub fn column(entry: &Entry, config: &Config) -> Option<String>` that returns `None` when no column is on.
4. Print it from the walk. Where does it go relative to the connector?

<details><summary>Hint for 1: avoid writing the triplet three times</summary>

Loop over an array of tuples: the shift, the special bit and its letter.

```rust
for (shift, special, letter) in [(6, 0o4000, 's'), (3, 0o2000, 's'), (0, 0o1000, 't')] {
    println!("{shift} {special:o} {letter}");
}
```
</details>

<details><summary>Hint for 3</summary>

Collect the parts in a `Vec<String>` and `join(" ")` them.
</details>

## Check

```sh
cargo test --test lesson_07
```

## Stretch

Add `--inodes` (width 7, before permissions). For `-u` you need `getpwuid` from C, which means the `libc` crate, `unsafe`, and `CStr`. It makes a good first look at calling C.
