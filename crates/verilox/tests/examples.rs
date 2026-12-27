// SPDX-License-Identifier: Apache-2.0
//! Runs the Rust examples as the guide and the READMEs show them and compares
//! what they print. `...` in a shown output stands for any text.

use std::env::consts::EXE_SUFFIX;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[allow(clippy::unwrap_used)] // only tests call it
fn read(path: &str) -> String {
    let text = std::fs::read_to_string(root().join(path)).unwrap();
    text.replace("\r\n", "\n")
}

/// `cargo test` builds the examples next to the tests.
#[allow(clippy::unwrap_used, clippy::expect_used)] // only tests call it
fn run(name: &str, arguments: &[&str], folder: &str) -> String {
    let test = std::env::current_exe().unwrap();
    let file = format!("examples/{name}{EXE_SUFFIX}");
    let program = test
        .ancestors()
        .map(|a| a.join(&file))
        .find(|p| p.is_file());
    let mut command = Command::new(program.expect("run all tests of the crate to build it"));
    let output = command
        .args(arguments)
        .current_dir(root().join(folder))
        .output();
    let output = output.unwrap();
    assert!(output.stderr.is_empty(), "{name}: {output:?}");
    String::from_utf8(output.stdout)
        .unwrap()
        .replace("\r\n", "\n")
}

fn matches(shown: &str, printed: &str) -> bool {
    let mut parts = shown.split("...");
    let Some(mut rest) = parts.next().and_then(|first| printed.strip_prefix(first)) else {
        return false;
    };
    let parts: Vec<&str> = parts.collect();
    let Some((last, middle)) = parts.split_last() else {
        return rest.is_empty();
    };
    for part in middle {
        let Some((_, after)) = rest.split_once(part) else {
            return false;
        };
        rest = after;
    }
    rest.ends_with(last)
}

/// The language and text of each fenced block.
fn blocks(page: &str) -> Vec<(&str, &str)> {
    let mut found = Vec::new();
    for (i, part) in page.split("\n```").enumerate() {
        if i % 2 == 1 {
            let (language, code) = part.split_once('\n').unwrap_or((part, ""));
            found.push((language, code));
        }
    }
    found
}

#[test]
fn examples_print_what_the_guide_shows() {
    let mut run_here = Vec::new();
    for page in ["library", "codegen"] {
        let page = read(&format!("docs/src/{page}.md"));
        for pair in blocks(&page).windows(2) {
            let command = pair[0].1.strip_prefix("cargo run -p verilox --example ");
            let Some((name, arguments)) = command.and_then(|c| c.split_once(" -- ")) else {
                continue;
            };
            let arguments: Vec<&str> = arguments.split_whitespace().collect();
            let printed = run(name, &arguments, "");
            assert_eq!(pair[1].0, "text", "{name}");
            let shown = format!("{}\n", pair[1].1);
            assert!(matches(&shown, &printed), "{name} prints\n{printed}");
            run_here.push(name.to_string());
        }
    }
    run_here.push("quick_start".to_string());
    for file in std::fs::read_dir(root().join("crates/verilox/examples")).unwrap() {
        let name = file.unwrap().path().file_stem().unwrap().to_owned();
        assert!(
            run_here.iter().any(|n| **n == *name),
            "{name:?} is on no page"
        );
    }
}

#[test]
fn readmes_show_the_quick_start() {
    let example = read("crates/verilox/examples/quick_start.rs");
    let code = &example[example.find("fn main").unwrap()..];
    let printed = run("quick_start", &[], "examples");
    for page in ["README.md", "crates/verilox/README.md"] {
        let page = read(page);
        let blocks = blocks(&page);
        let at = blocks.iter().position(|b| b.0 == "rust").unwrap();
        assert_eq!(format!("{}\n", blocks[at].1), code);
        assert_eq!(blocks[at + 1], ("text", printed.trim_end()));
    }
}

#[test]
fn an_ellipsis_stands_for_any_text() {
    for (shown, printed, same) in [
        ("a\n", "a\n", true),
        ("a\n", "a\nb\n", false),
        ("a...c", "abbc", true),
        ("...b...d...", "abcde", true),
        ("a...d...b", "a b d", false),
        ("a...a", "a", false),
    ] {
        assert_eq!(matches(shown, printed), same, "{shown} {printed}");
    }
}
