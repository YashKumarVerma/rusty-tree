# 11. Renderers

**Build:** `-J` for JSON and `-o FILE`, by putting output behind a trait.

## Concepts

### A trait object is `struct listingcalls`

The C version switches formats with a struct of function pointers:

```c
struct listingcalls {
  void (*intro)(void);
  int (*printfile)(char *dirname, char *filename, struct _info *file, int descend);
  void (*report)(struct totals tot);
  /* ... */
};
```

That is a hand-written vtable. In Go you would write an interface. In Rust, a trait:

```rust
use std::io::{self, Write};

trait Renderer {
    fn begin(&mut self, _out: &mut dyn Write) -> io::Result<()> {
        Ok(()) // default: do nothing. Replaces null_intro() in C.
    }
    fn root(&mut self, out: &mut dyn Write, name: &str) -> io::Result<()>;
}

struct Text;
struct Json;

impl Renderer for Text {
    fn root(&mut self, out: &mut dyn Write, name: &str) -> io::Result<()> {
        writeln!(out, "{name}")
    }
}

impl Renderer for Json {
    fn begin(&mut self, out: &mut dyn Write) -> io::Result<()> {
        writeln!(out, "[")
    }
    fn root(&mut self, out: &mut dyn Write, name: &str) -> io::Result<()> {
        writeln!(out, "{{\"name\":\"{name}\"}}") // {{ prints a literal {
    }
}

fn pick(json: bool) -> Box<dyn Renderer> {
    if json { Box::new(Json) } else { Box::new(Text) }
}

fn show() -> io::Result<()> {
    let mut out = io::stdout().lock();
    let mut renderer = pick(true);
    renderer.begin(&mut out)?;
    renderer.root(&mut out, "src")
}
show().unwrap();
```

### `dyn` or generics

| | `Box<dyn Renderer>` | `fn run<R: Renderer>(r: R)` |
|---|---|---|
| Chosen at | Run time | Compile time |
| Cost | One pointer hop per call | None, but a copy of the code per type |
| Closest to | Go interface | C++ template |

The format comes from a flag, so use `dyn`.

### Write is io.Writer

A `Vec<u8>` implements `Write`, so you can test a renderer without touching stdout:

```rust
use std::io::Write;

let mut buffer: Vec<u8> = Vec::new();
writeln!(buffer, "hello").unwrap();
assert_eq!(buffer, b"hello\n");
```

### Buffering and broken pipes

`println!` locks stdout and flushes on every newline. Wrapping `stdout().lock()` in a `BufWriter` turns many small writes into a few large ones. It flushes when dropped but swallows errors there, so call `flush()?` yourself.

`println!` also *panics* when the reader goes away. Try `cargo run -- / | head -1` on your current version. With `writeln!` you get an `Err` of kind `BrokenPipe`, which you can treat as a normal exit.

## JSON format

```text
[
    {"type":"directory","name":".","contents":[
        {"type":"file","name":"Cargo.toml"},
        {"type":"link","name":"latest","target":"src"}
    ]}
,    {"type":"report","directories":2,"files":1}
]
```

- 4 spaces per level, starting at one level.
- `contents` appears only if there are children (or an error).
- The odd `,    {` before the report is what real `tree` prints. With `--noreport` that line is left empty.
- Types: `file`, `directory`, `link`, `fifo`, `socket`, `block`, `char`, and `unknown` for a missing root.
- Escape `"`, `\` and control characters. Unknown control characters become `\u` plus four hex digits.

## Exercises

1. Create `src/render/mod.rs` with the trait and `Totals`. Methods: `begin`, `root`, `report`, `end`. JSON needs to know which root is last, so pass a `last: bool`.
2. Move the existing output to `src/render/text.rs`, using `writeln!(out, ...)?` everywhere. Run all the tests.
3. Write `src/render/json.rs`. Unit test `escape` on its own.
4. Choose the output with `Box<dyn Write>`: a `File` for `-o`, else stdout. Both inside a `BufWriter`.
5. Make `main` treat `BrokenPipe` as success.

<details><summary>Hint: a renderer that holds the config</summary>

`struct Text<'a> { config: &'a Config }`, and `impl Renderer for Text<'_>`. The `'_` means "some lifetime, I don't need to name it".
</details>

<details><summary>Hint for 5</summary>

A `match` arm can have a guard: `Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ...`
</details>

## Check

```sh
cargo test --test lesson_11
cargo run -q -- -J | python3 -m json.tool > /dev/null && echo valid
```

## Stretch

- Time `cargo run --release -- /usr > /dev/null` with and without `BufWriter`.
- Add `mode`, `prot` and `size` to the JSON when `-p` or `-s` is on. Compare with real `tree -Jps`.
