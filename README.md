# clean-my-downloads

A small Rust CLI tool that sorts your `Downloads` folder by file type — built as a first hands-on Rust project while learning [Laravel Rust](https://github.com/laravel/laravel-rust).

## What it does

Scans the top level of your `Downloads` folder and moves each file into a category subfolder based on its extension:

| Extension(s) | Folder |
|---|---|
| `jpg`, `png`, `jpeg` | Pictures |
| `pdf`, `docx`, `txt` | Documents |
| `mp3`, `wav` | Music |
| `mp4`, `mkv` | Videos |
| `zip`, `rar` | Zips |
| anything else | Others |

## Usage

Preview what would happen without moving anything:
```bash
cargo run -- --dry-run
```

Actually sort the files:
```bash
cargo run
```

Example output:
```
Cleaning:C:\Users\you/Downloads
Moved invoice.pdf to Documents
Moved photo.jpg to Pictures
Cleaned 2 files:
Documents: 1
Pictures: 1
Cleaning completed!
```

## Why

Built as a weekend project to get hands-on with Rust fundamentals — reading directories (`std::fs`), pattern matching, CLI argument parsing, and `HashMap` counters — without needing a web framework or async runtime.
