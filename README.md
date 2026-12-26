# rusty-tree

A Rust port of `tree` 2.3.2, built one lesson at a time to learn the language.

## How each lesson works

1. Read the lesson. Type the snippets, don't paste them.
2. Build that lesson's part of `tree` in `src/`.
3. Run its tests, for example `cargo test --test lesson_03`.
4. Run `cargo clippy` and `cargo fmt`, commit, move on.

The tests run your binary and compare its output, so your internal design is yours to change. Earlier lessons' tests should keep passing. Plain `cargo test` also runs future lessons, so expect failures there until the end.

## Lessons

| # | You build | Rust you learn | C source |
|---|---|---|---|
| [01](lessons/01-hello-cargo.md) | Print the directory arguments | cargo, `let`/`mut`, `String` vs `&str`, `Vec` | `main()` in `tree.c` |
| [02](lessons/02-read-a-directory.md) | List one directory, sorted | `Result`, `?`, `match`, `Option` | `read_dir()` |
| [03](lessons/03-draw-the-tree.md) | The recursive tree drawing | structs, ownership, borrowing, slices | `listdir()`, `indent()` |
| [04](lessons/04-count-and-report.md) | Summary line, errors, exit codes | `&mut`, `impl`, `derive`, borrow rules | `unix_report()` |
| [05](lessons/05-options.md) | `-a -d -f -i -L --noreport` | enums with data, modules, custom errors | option loop in `main()` |
| [06](lessons/06-links-and-file-types.md) | Symlinks, `-F`, `-l` | `Option` combinators, `HashSet`, struct lifetimes | `getinfo()`, `findino()` |
| [07](lessons/07-metadata-columns.md) | `-p -s -h --si` | integers, casts, bit operations, unit tests | `prot()`, `psize()` |
| [08](lessons/08-sorting.md) | `-r -t -v -U --sort --dirsfirst` | closures, `fn` pointers, `Ordering`, `FromStr` | `alnumsort()` and friends |
| [09](lessons/09-pattern-matching.md) | `-P -I` | slice patterns, lifetimes in functions | `patmatch()` |
| [10](lessons/10-tree-in-memory.md) | `--prune --du` | owned recursive data, refactoring, iterators | `unix_getfulltree()` |
| [11](lessons/11-renderers.md) | `-J -o` | traits, `Box<dyn Trait>`, `Write` | `struct listingcalls`, `json.c` |
| [12](lessons/12-colors.md) | `-C -n` | `HashMap`, returning borrows, `let` chains | `color.c` |

Lessons 3, 6 and 10 are the hard ones: ownership, lifetimes and a real refactor. Expect to spend longer there.

## The original as a reference

```sh
brew install tree
TREE_BIN=/opt/homebrew/bin/tree cargo test   # same tests, run against the C program
```

All tests in this repo pass against the C version. If your output differs from a test, the test is showing what real `tree` does.

Source: `https://github.com/Old-Man-Programmer/tree`, tag `2.3.2`. Read the C function *after* finishing a lesson, then compare.

To compare on a real directory (`LC_COLLATE=C` makes the C version sort by bytes, as yours does):

```sh
diff <(LC_COLLATE=C tree ~/Desktop) <(cargo run -q -- ~/Desktop)
```

## Rules of the course

- Standard library only. `clap`, `walkdir`, `ignore` and `serde_json` would each delete a lesson.
- `.unwrap()` is fine while exploring. Remove it before a lesson is done.
- When the borrow checker complains, read the whole error and run `rustc --explain E0382` with its code. Adding `.clone()` to get moving is fine; revisit it later.

## The website

The lessons are also a static site in `docs/`, generated from this file and `lessons/*.md`. Edit the markdown, then rebuild:

```sh
uv run site/build.py
```

## Left out on purpose

HTML and XML output, `--gitignore`, `--info`, `--fromfile`, `-u`, `-g`, `-D`, `-x`, charsets, OSC 8 links and escaping of non-printable names. After lesson 12, `--gitignore` is the best next project: it reuses your glob matcher and needs a stack of rule sets.

## Licence

The original is GPL-2.0-or-later. A port written by following its source is likely a derivative work, so use the same licence if you publish this.
