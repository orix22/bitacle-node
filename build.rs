#![allow(clippy::expect_used, reason = "a build script has nobody to report to: it fails the build")]

//! Generates the table of embedded languages from the `i18n/*/` directories (see `i18n_scan.rs`).

#[path = "i18n_scan.rs"]
mod i18n_scan;

fn main() {
    let root = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("set by cargo")).join("i18n");
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("set by cargo")).join("languages.rs");
    // Without the feature only English (the fallback) and Catalan are embedded.
    let all = std::env::var_os("CARGO_FEATURE_ALL_LANGUAGES").is_some();
    let only: &[&str] = &["en", "ca"];
    let source = i18n_scan::table_source(&root, if all { None } else { Some(only) }).expect("scanning i18n/");
    std::fs::write(out, source).expect("writing languages.rs");
    println!("cargo::rerun-if-changed=i18n");
    println!("cargo::rerun-if-changed=i18n_scan.rs");
    println!("cargo::rerun-if-env-changed=CARGO_FEATURE_ALL_LANGUAGES");
}
