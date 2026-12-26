//! Shared helpers for the lesson tests. You don't need to edit this file,
//! but by lesson 6 you should be able to read all of it.
#![allow(dead_code)]

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Output {
    pub stdout: String,
    pub stderr: String,
    pub code: i32,
}

/// A throwaway directory, deleted when it goes out of scope (see `Drop` below).
pub struct Fixture {
    pub root: PathBuf,
}

impl Fixture {
    pub fn new(name: &str) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        Fixture { root }
    }

    pub fn dir(self, path: &str) -> Self {
        fs::create_dir_all(self.root.join(path)).unwrap();
        self
    }

    /// Create a file of `size` bytes, plus any missing parent directories.
    pub fn file(self, path: &str, size: usize) -> Self {
        let full = self.root.join(path);
        fs::create_dir_all(full.parent().unwrap()).unwrap();
        fs::write(&full, vec![b'x'; size]).unwrap();
        self.mode(path, 0o644)
    }

    pub fn mode(self, path: &str, mode: u32) -> Self {
        fs::set_permissions(self.root.join(path), fs::Permissions::from_mode(mode)).unwrap();
        self
    }

    pub fn link(self, path: &str, target: &str) -> Self {
        symlink(target, self.root.join(path)).unwrap();
        self
    }

    /// Set a file's modification time, in seconds since 1970.
    pub fn mtime(self, path: &str, secs: u64) -> Self {
        let time = std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs);
        let file = fs::File::options().write(true).open(self.root.join(path)).unwrap();
        file.set_modified(time).unwrap();
        self
    }

    pub fn run(&self, args: &[&str]) -> Output {
        self.run_env(args, &[])
    }

    pub fn run_env(&self, args: &[&str], env: &[(&str, &str)]) -> Output {
        // TREE_BIN lets you point the same tests at the original C program.
        let bin = std::env::var("TREE_BIN").unwrap_or(env!("CARGO_BIN_EXE_tree").to_string());
        let out = Command::new(bin)
            .args(args)
            .current_dir(&self.root)
            .env_remove("LC_ALL")
            .env_remove("LS_COLORS")
            .env_remove("TREE_COLORS")
            .env_remove("NO_COLOR")
            .env_remove("CLICOLOR")
            .env_remove("CLICOLOR_FORCE")
            .env("TERM", "xterm")
            .env("LC_COLLATE", "C") // plain byte order, which is what Rust's sort does
            .env("LC_CTYPE", "en_US.UTF-8")
            .envs(env.iter().copied())
            .output()
            .expect("could not run the tree binary");
        Output {
            stdout: String::from_utf8(out.stdout).unwrap(),
            stderr: String::from_utf8(out.stderr).unwrap(),
            code: out.status.code().unwrap_or(-1),
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// The real tree draws `│` followed by two NON-BREAKING spaces (U+00A0).
/// Expected output in the tests uses normal spaces, so convert before comparing.
pub fn plain(s: &str) -> String {
    s.replace('\u{a0}', " ")
}

/// Assert that stdout starts with `expected`. Ignores whatever follows, so
/// early lessons keep passing once you add the summary line.
#[track_caller]
pub fn assert_tree(out: &Output, expected: &str) {
    let actual = plain(&out.stdout);
    let expected = expected.trim_start_matches('\n');
    assert!(
        actual.starts_with(expected),
        "\n--- expected (start of output) ---\n{expected}\n--- got ---\n{actual}\n--- stderr ---\n{}",
        out.stderr
    );
}

/// Assert the whole of stdout.
#[track_caller]
pub fn assert_all(out: &Output, expected: &str) {
    let actual = plain(&out.stdout);
    let expected = expected.trim_start_matches('\n');
    assert!(
        actual == expected,
        "\n--- expected ---\n{expected}\n--- got ---\n{actual}\n--- stderr ---\n{}",
        out.stderr
    );
}

/// The project most lessons run against.
pub fn sample(name: &str) -> Fixture {
    Fixture::new(name)
        .file("Cargo.toml", 120)
        .file("docs/guide.md", 2048)
        .file("docs/img/logo.png", 5000)
        .file("src/main.rs", 300)
        .file("src/walk.rs", 40)
        .file(".hidden/secret", 7)
        .file(".env", 9)
}
