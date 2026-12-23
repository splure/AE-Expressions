# AE Expressions

After Effects expressions, sorted into sections, with a copy button on each. The controls and motion come from Splure OS Apex.

```sh
cargo run --release
```

Needs Rust 1.95 or newer (`rustup update`). The built app is `target/release/ae-expressions` (`.exe` on Windows). Fonts and expressions are compiled in, so that one file is all you need.

- **Add or edit expressions:** `assets/expressions.md`, then rebuild. `##` starts a section, `###` an expression, and `> Scale, Position` lists the properties it goes on. Properties used at least twice become filters on the All page.
- **Colours, fonts and sizes:** `src/theme.rs`.
- **Section emojis and colours:** `SECTIONS` in `src/theme.rs`, in the same order as the sections.
