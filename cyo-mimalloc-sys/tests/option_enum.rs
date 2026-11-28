//! Checks that `mi_option_t` declares every option of `mi_option_e` in the
//! vendored `mimalloc.h`, with the same name and value.
//!
//! An upstream update can rename an option or add one. A Rust variant with a
//! stale value would then set a different option, or index past the end of
//! mimalloc's option table.

use std::fs;
use std::path::Path;

mod common;

use common::{strip_c_comments_and_strings, strip_rust_comments};

/// Returns the options of `mi_option_e`, as names without the `mi_option_`
/// prefix, each with its value. Deprecated options and the aliases after
/// `_mi_option_last` are left out.
fn header_options() -> Vec<(String, usize)> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("c_src/mimalloc/include/mimalloc.h");
    let header = strip_c_comments_and_strings(&fs::read_to_string(&path).unwrap());
    let start = header
        .find("typedef enum mi_option_e")
        .expect("mimalloc.h declares no `mi_option_e`");
    let body = &header[start..];
    let body = &body[body.find('{').unwrap() + 1..body.find("_mi_option_last").unwrap()];

    let mut options = Vec::new();
    for (value, entry) in body
        .split(',')
        .map(str::trim)
        .filter(|e| !e.is_empty())
        .enumerate()
    {
        assert!(
            !entry.contains('='),
            "mi_option_e assigns a value to {entry}; the test counts values from 0"
        );
        let name = entry
            .strip_prefix("mi_option_")
            .unwrap_or_else(|| panic!("mi_option_e entry {entry} does not start with mi_option_"));
        if !name.starts_with("deprecated_") {
            options.push((name.to_owned(), value));
        }
    }
    options
}

/// Returns the variants of `mi_option_t` in `src/lib.rs`, as names without the
/// `mi_option_` prefix, each with its value.
fn binding_options() -> Vec<(String, usize)> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/lib.rs");
    let source = strip_rust_comments(&fs::read_to_string(&path).unwrap());
    let start = source
        .find("pub enum mi_option_t")
        .expect("src/lib.rs declares no `mi_option_t`");
    let body = &source[start..];
    let body = &body[body.find('{').unwrap() + 1..body.find('}').unwrap()];

    body.split(',')
        .map(str::trim)
        .filter(|e| !e.is_empty())
        .map(|entry| {
            let (name, value) = entry
                .split_once('=')
                .unwrap_or_else(|| panic!("variant {entry} has no explicit value"));
            let name = name.trim().strip_prefix("mi_option_").unwrap();
            (name.to_owned(), value.trim().parse().unwrap())
        })
        .collect()
}

#[test]
fn every_option_is_bound_with_its_value() {
    let header = header_options();
    let bindings = binding_options();
    assert!(
        header.len() > 40,
        "found only {} options in mimalloc.h",
        header.len()
    );

    for (name, value) in &header {
        assert!(
            bindings.contains(&(name.clone(), *value)),
            "mimalloc.h declares mi_option_{name} = {value}, but mi_option_t has no such variant",
        );
    }
    for (name, value) in &bindings {
        assert!(
            header.contains(&(name.clone(), *value)),
            "mi_option_t declares mi_option_{name} = {value}, but mimalloc.h does not",
        );
    }
}
