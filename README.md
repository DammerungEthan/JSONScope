<h1 align="center">JSONScope</h1>

<p align="center">
  A native desktop app to explore, edit and validate JSON documents.<br>
  Written entirely in Rust. No Electron, no web view, no network access.
</p>

<p align="center">
  <a href="https://github.com/DammerungEthan/JSONScope/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/DammerungEthan/JSONScope/actions/workflows/ci.yml/badge.svg"></a>
  <img alt="Rust 1.95+" src="https://img.shields.io/badge/rust-1.95%2B-orange">
  <img alt="Platforms: Linux and Windows" src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows-blue">
  <a href="LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-green"></a>
</p>

![JSONScope with a document open: the tree on the left, the editor on the right and the selected node highlighted in both](docs/screenshots/main.png)

## Features

- **Two views, one document.** Text editor and hierarchical tree side by side. Select a node to highlight it in the editor.
- **A real editor.** Syntax highlighting, line numbers, undo and redo.
- **Validation as you type**, with line and column. The tree keeps the last valid version while you fix errors.
- **JSONPath** of the selected node, ready to copy.
- **Format and minify** that only change whitespace: key order, duplicate keys, number spelling and string escapes are preserved.
- **Safe saving.** A failed write does not damage the original file, BOM and Windows line endings are preserved, and you are warned before losing changes.
- **Dark and light themes.**

## Screenshots

### Light theme

Keys with spaces get a bracketed path, shown in the status bar.

![Light theme with a nested value selected](docs/screenshots/light.png)

### Validation errors

**Validate** moves the cursor to the first error. Format and minify are disabled until it is fixed.

![A validation error with its line and column](docs/screenshots/error.png)

### Unsaved changes

![Dialog asking whether to save, discard or cancel](docs/screenshots/unsaved.png)

## Installation

Download from the [latest release](https://github.com/DammerungEthan/JSONScope/releases/latest).

- **Linux** (x86_64, glibc 2.35 or newer, for example Ubuntu 22.04 or Debian 12):

  ```sh
  chmod +x JSONScope-x86_64.AppImage
  ./JSONScope-x86_64.AppImage
  ```

- **Windows** (x86_64): run `jsonscope.exe`. It is not code-signed, so SmartScreen may warn about it.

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

[MIT](LICENSE)
