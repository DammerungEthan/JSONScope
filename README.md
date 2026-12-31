# JSONScope

A small native desktop app to explore, edit and validate JSON documents. Written entirely in Rust, works offline, runs on Linux and Windows.

![JSONScope with the dark theme](docs/screenshot-dark.png)

<details>
<summary>Light theme, showing a validation error</summary>

![JSONScope with the light theme](docs/screenshot-light.png)

</details>

## Features

- Text editor and hierarchical tree side by side, kept in sync.
- Syntax highlighting, line numbers, undo and redo.
- Continuous validation with line and column. The tree keeps the last valid version while you fix errors.
- Selecting a tree node highlights it in the editor and shows its JSONPath, which you can copy.
- Format (2 spaces) and minify. Both only change whitespace: key order, duplicate keys, number spelling and string escapes are preserved.
- Safe saving: a failed write does not damage the original file. BOM and Windows line endings are preserved.
- Warning before unsaved changes are lost.
- Dark (default) and light themes.

## Installation

There are no published releases yet. Every push is built by [GitHub Actions](../../actions), and the Linux and Windows binaries are attached to each successful run as artifacts. Or build from source.

On Linux, run `chmod +x jsonscope` after downloading the artifact.

## Building from source

Requires Rust 1.95 or newer ([rustup](https://rustup.rs)).

```sh
git clone https://github.com/DammerungEthan/JSONScope.git
cd JSONScope
cargo build --release
```

The binary is `target/release/jsonscope` (`jsonscope.exe` on Windows).

**Linux** (Debian/Ubuntu) build dependencies:

```sh
sudo apt install build-essential pkg-config libxkbcommon-dev libwayland-dev
```

File dialogs use the XDG desktop portal (for example `xdg-desktop-portal-gtk`), with `zenity` as a fallback.

**Windows** needs the MSVC toolchain (Visual Studio Build Tools with the C++ workload).

Or install it into your Cargo bin folder:

```sh
cargo install --locked --path .
```

## Usage

Open a file with **Open…**, edit on the right and browse on the left. Double-click a node or click its arrow to expand it; right-click to copy its path.

| Shortcut | Action |
| --- | --- |
| Ctrl+O | Open |
| Ctrl+S | Save |
| Ctrl+Shift+S | Save as |
| Ctrl+Z | Undo |
| Ctrl+Y or Ctrl+Shift+Z | Redo |

## Limitations

- Files must be UTF-8. Nesting deeper than 128 levels is reported as invalid.
- Syntax highlighting is turned off above 200 KB.
- Large files are slower: on the development machine, a keystroke took about 25 ms at 1 MB, 130 ms at 5 MB and 520 ms at 20 MB.
- When an object repeats a key, the tree shows only the last value. The text keeps all of them.
- A file with mixed line endings is saved with Windows line endings.

## Development

```sh
cargo test
cargo clippy --all-targets
```

| Module | Responsibility |
| --- | --- |
| `core` | JSON parsing, validation, formatting, node location |
| `editor` | Text editing and highlighting |
| `viewer` | Tree view |
| `ui` | Layout, toolbar, status bar, themes |
| `services` | File reading and writing |
| `app` | Application state and coordination |

## Built with

[Rust](https://www.rust-lang.org), [egui / eframe](https://github.com/emilk/egui), [serde_json](https://github.com/serde-rs/json), [syntect](https://github.com/trishume/syntect), [rfd](https://github.com/PolyMeilex/rfd) and [anyhow](https://github.com/dtolnay/anyhow).

## License

No license has been chosen yet, so all rights are reserved.
