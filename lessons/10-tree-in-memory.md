# 10. The tree in memory

**Build:** `--prune` drops empty directories, `--du` sums directory contents.

Neither works while printing as you walk. You must see a directory's contents before you print its name. So this lesson is a refactor: **walk first, print second.**

## Concepts

### Owned recursive data

```rust
struct Entry {
    name: String,
    size: u64,
    children: Vec<Entry>,
}

fn total(e: &Entry) -> u64 {
    e.size + e.children.iter().map(total).sum::<u64>()
}

let tree = Entry {
    name: "src".to_string(),
    size: 10,
    children: vec![Entry { name: "main.rs".to_string(), size: 5, children: vec![] }],
};
println!("{} {}", tree.name, total(&tree));
```

Each `Entry` owns its children. When the root goes out of scope, the whole tree is freed. The C version needs `free_dir()` and calls it from many exit paths.

A struct can't contain *itself* directly, since its size would be infinite:

```rust,compile_fail
struct Entry {
    child: Option<Entry>, // error[E0072]: recursive type has infinite size
}
```

`Vec` works because it stores a pointer to the heap. For a single child you would write `Option<Box<Entry>>`. `Box` is a `unique_ptr`.

A tree suits Rust well because ownership runs one way. Parent pointers would need `Rc` and `Weak`, or indices into a `Vec`. Avoid needing them.

### Three ways to loop

| Loop | You get | The vector afterwards |
|---|---|---|
| `for e in &v` | `&Entry` | Untouched |
| `for e in &mut v` | `&mut Entry` | Modified in place |
| `for e in v` | `Entry` | Consumed |

### `retain`

```rust
let mut sizes = vec![0, 5, 0, 7];
sizes.retain(|s| *s > 0);
assert_eq!(sizes, [5, 7]);
```

The C code prunes by shifting the array left inside a loop.

## The trade-off

The original keeps both modes: streaming by default, full tree only when an option needs it. You will always build the full tree. That costs memory, and nothing prints until the walk ends. In return you maintain one code path. For a learning project that is the right trade. For `tree /` on a big disk, streaming is better.

## Rules

- `--prune` removes a directory if it has no children *after* its own children were pruned and filtered. With `-L`, a directory at the depth limit has no children and so disappears. Real `tree` does this too.
- `--du` implies `-s`. A directory's size is its own size plus all of its children's.
- With `--du`, the report starts with a space, the total formatted as in the column, ` bytes` (omitted with `-h` or `--si`) and ` used in `.
- `--sort=size` with `--du` sorts by the summed sizes, so sort after summing.

## Exercises

1. Commit. This refactor touches most files, and the existing tests are your safety net.
2. Add `children: Vec<Entry>` and `error: Option<String>` to `Entry`.
3. Change `Walker` so that it returns data and prints nothing:
   - `pub fn root(&mut self, name: &str) -> Entry`
   - `fn children(&mut self, dir: &Path, depth: usize) -> io::Result<Vec<Entry>>`
4. Move all printing to a function that takes `&Entry`. Compute `Totals` from the finished tree.
5. Get lessons 1 to 9 passing again **before** adding anything new.
6. Add `--prune`, then `--du`.

<details><summary>Hint: the borrow error in the loop</summary>

`for entry in &mut entries { self.descend(entry, depth); }` is fine because `entries` is a local variable, not part of `self`. If you pass `&entry.path` along with `&mut *entry`, you borrow the same entry twice. Clone the path first, or have the method return the children and assign them afterwards.
</details>

<details><summary>Hint: a root that doesn't exist</summary>

You still need an `Entry` to print its name and error. `kind: Option<FileKind>` with `None` for "unknown" is one honest way to represent it.
</details>

## Check

```sh
for n in 01 02 03 04 05 06 07 08 09 10; do cargo test -q --test lesson_$n || break; done
```

## Stretch

Implement `Drop` for `Entry` with a `println!`, and watch the order in which a small tree is freed. Remove it afterwards.
