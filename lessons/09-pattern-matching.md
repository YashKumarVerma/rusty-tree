# 09. Pattern matching

**Build:** `-P '*.rs'` to keep files and `-I 'target|*.log'` to drop entries, using your own glob matcher.

## Concepts

### Slice patterns

`match` can take a slice apart. It is like Python's `case [first, *rest]`, but checked for missing cases:

```rust
fn sum(xs: &[i32]) -> i32 {
    match xs {
        [] => 0,
        [first, rest @ ..] => first + sum(rest),
    }
}
assert_eq!(sum(&[1, 2, 3]), 6);
```

`rest @ ..` is a borrowed sub-slice, so nothing is copied. A glob matcher is this function with more arms.

### Why `Vec<char>`

You can't index a `String` with `s[0]`. It is UTF-8, so a "character" has no fixed width. Go's `s[0]` silently gives you a byte. Here, collect the characters first:

```rust
let text = "é.rs";
let chars: Vec<char> = text.chars().collect();
assert_eq!(text.len(), 5);   // bytes
assert_eq!(chars.len(), 4);  // characters
```

### Lifetimes in function signatures

When a function returns a borrow, the compiler must know which input it came from. With one reference input it works that out. With two, you say it:

```rust
fn after<'a>(text: &'a str, marker: &str) -> Option<&'a str> {
    let at = text.find(marker)?;   // ? works on Option too
    Some(&text[at + marker.len()..])
}
assert_eq!(after("a]rest", "]"), Some("rest"));
```

The result borrows from `text`, not from `marker`. You need this shape to parse `[a-z]`, where you return whether it matched *and* the rest of the pattern.

## Rules

| Pattern | Matches |
|---|---|
| `*` | Any run of characters, including none |
| `?` | Exactly one character |
| `[abc]`, `[a-z]` | One character from the set |
| `[^a-z]` | One character not in the set |
| `\x` | A literal `x` |
| `a\|b` | Either pattern (the bar is unescaped on the command line) |

- The whole name must match, not a part of it.
- `-P` filters only non-directories. Directories stay even if nothing inside matches; lesson 10 fixes that with `--prune`. A link to a directory counts as a non-directory unless `-l` is on.
- `-I` drops anything, directories included.
- Both can repeat. An entry passes if any pattern matches.

## Exercises

1. In `src/glob.rs`, write `pub fn matches(pattern: &str, name: &str) -> bool`. Split on `|`, then hand each part to a recursive `fn match_here(pat: &[char], text: &[char]) -> bool`.
2. Start with two arms: `[]` and a literal `[c, rest @ ..]`. Add `?`, then `*`, then `[...]`. Write a unit test before each.
3. Drive the tests with a table, as you would in Go:

```rust
for (pattern, name, want) in [("a*", "abc", true), ("a", "abc", false)] {
    let got = if pattern.ends_with('*') { name.starts_with('a') } else { name == pattern };
    assert_eq!(got, want, "{pattern} vs {name}");
}
```

4. Add `include: Vec<String>` and `exclude: Vec<String>` to `Config`, and a `keep(&self, entry: &Entry) -> bool` method on `Walker`.
5. What should an unclosed `[abc` do? Pick something that can't panic, and test it.

<details><summary>Hint for `*`</summary>

Try every possible length for the star. If the rest of the pattern matches the text from position `i` for *any* `i` in `0..=text.len()`, it matches. Iterators have `.any(...)`.
</details>

<details><summary>Hint for "unreachable pattern" warnings</summary>

Arms are tried top to bottom. The literal arm matches any character, so it goes last.
</details>

## Check

```sh
cargo test --test lesson_09
```

## Stretch

- Match `aaaaaaaaaaaaaaaaaaaaaaaaaaaa` against `*a*a*a*a*a*a*a*a*b` and time it. Backtracking is exponential in the number of stars. The fix remembers only the most recent star, with no recursion.
- The original also matches patterns containing `/` against each suffix of the path, so `-P 'src/*.rs'` works. Add that. Note that `*` must then stop at `/`.
