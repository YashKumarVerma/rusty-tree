# 08. Sorting

**Build:** `-r -t -v -U --sort=X --dirsfirst --filesfirst`.

## Concepts

### Ordering

C comparators return negative, zero or positive. Rust returns an enum: `Less`, `Equal` or `Greater`. That lets you chain comparisons:

```rust
use std::cmp::Ordering;

let (a, b) = (("x", 20), ("y", 20));
let order = b.1.cmp(&a.1)              // larger first
    .then_with(|| a.0.cmp(b.0));       // tie: by name
assert_eq!(order, Ordering::Less);
```

Python sorts by a key tuple, `key=lambda e: (-e.size, e.name)`. `sort_by_key` does the same, but its key can't easily borrow from the element, so `sort_by` is the usual choice with strings.

### Closures

`|a, b| a.cmp(b)` is Python's `lambda` or Go's `func` literal. A closure can use surrounding variables:

```rust
let reverse = true;
let mut v = vec![1, 3, 2];
v.sort_by(|a, b| {
    let o = a.cmp(b);
    if reverse { o.reverse() } else { o }
});
assert_eq!(v, [3, 2, 1]);
```

### Function pointers

Closures that capture nothing can be stored as plain `fn` pointers. This is the C version's `basesort`, with types checked:

```rust
use std::cmp::Ordering;

let largest_first = true;
let compare: fn(&u64, &u64) -> Ordering = if largest_first {
    |a, b| b.cmp(a)
} else {
    |a, b| a.cmp(b)
};
assert_eq!(compare(&1, &2), Ordering::Greater);
```

Without the annotation this fails: each closure has its own anonymous type, so the two branches wouldn't match.

### FromStr

Implement `FromStr` and `.parse()` works on your type:

```rust
use std::str::FromStr;

#[derive(Debug, PartialEq)]
enum SortKey {
    Name,
    Size,
}

impl FromStr for SortKey {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "name" => Ok(SortKey::Name),
            "size" => Ok(SortKey::Size),
            other => Err(format!("unknown sort {other}")),
        }
    }
}

assert_eq!("size".parse(), Ok(SortKey::Size));
```

## Rules

| Option | Order |
|---|---|
| default, `--sort=name` | Bytes of the name |
| `-v`, `--sort=version` | Digit runs compared as numbers: `v2` before `v10` |
| `-t`, `--sort=mtime` | **Oldest** first, the opposite of `ls -t` |
| `--sort=ctime` | Oldest status change first |
| `--sort=size` | Largest first |
| `-U`, `--sort=none` | As read, unsorted |

- Ties fall back to name.
- `-r` reverses the order *within* the directory and file groups. It never flips which group comes first.
- `--sort=X` with an unknown value: `Sort type 'X' not valid, should be one of: name,version,size,mtime,ctime,none`.

## Exercises

1. Create `src/sort.rs` with `SortKey` and `Group { Mixed, DirsFirst, FilesFirst }`. Implement `FromStr` with your `ArgError` as the error type, so `?` works in the parser.
2. Write `pub fn sort(entries: &mut [Entry], config: &Config)`. Why `&mut [Entry]` and not `&mut Vec<Entry>`?
3. Add `mtime` and `ctime` to `Entry` (from `MetadataExt`).
4. Write `fn natural_cmp(a: &str, b: &str) -> Ordering` and unit test `v2`/`v10`, `a`/`a1`, `1.9.3`/`1.10.0`.
5. Try to use `natural_cmp` on `file99999999999999999999999`. If you parsed to an integer, what happened? Compare the digit strings instead: strip leading zeros, then longer wins, then byte order.

<details><summary>Hint for 4</summary>

If both strings start with digits, compare those runs. Otherwise compare one `char` from each. Loop on the remainders. `s.find(|c: char| !c.is_ascii_digit())` finds where a run ends, and `s.split_at(end)` cuts there.
</details>

## Check

```sh
cargo test --test lesson_08
```

**Known difference:** the original uses `strverscmp`, which treats leading zeros like decimal fractions. Names such as `2b05...` or `000ff...` can sort differently from yours under `-v`. That is fine.

## Stretch

Read `strverscmp.c` and replicate it. It is a small state machine and fits an enum plus `match` on a tuple.
