# Languages

One directory per language: `i18n/<code>/bitacle-node.ftl` (the texts) and `i18n/<code>/meta.toml`:

```toml
name = "Català"          # the language in itself
english_name = "Catalan"
status = "machine"       # "machine" or "reviewed" (en and ca are reviewed)
```

## Adding a language

1. Create the directory with a copy of `en/bitacle-node.ftl` translated, and the `meta.toml`.
2. Done: `build.rs` scans `i18n/*/` and embeds every directory; nothing in the code lists the languages.
   Only the codes in `ALLOWED` (`src/i18n.rs`: `bg cs de el es fr hu it pl pt ro` plus `ca eu gl`) pass the tests.
3. `tools/check.sh` checks: same keys and same variables as `en`, no formatting errors, every selector has `*[other]`,
   no Unicode isolation marks, valid `meta.toml`.

A key a language lacks falls back to `en` before the key itself is shown, but that is only a safety net: a new text
must be added to **every** language in the same change (the tests fail otherwise).

## Size

Each language adds its `.ftl` to the binary: about 25-35 KB per language (about 40 KB for Bulgarian and Greek,
whose letters take two bytes), so about 0.45 MB for 15 languages.
`cargo build --no-default-features` leaves the feature `all-languages` out and embeds only `en` and `ca`.
