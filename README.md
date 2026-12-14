# pdf-sec

[![build](https://github.com/anuradhaneo/pdf-sec/actions/workflows/release.yml/badge.svg?branch=main)](https://github.com/anuradhaneo/pdf-sec/actions/workflows/release.yml?query=branch%3Amain)

[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

Adds a password to a PDF file, or removes it. To add one, give the new password; the file is encrypted with AES-256. To remove one, give the current password; the tool writes an unprotected copy.

## Installation

Download the file for your platform from the [Releases page](../../releases); the [file list](#github-actions-builds) says which one is which. Then rename it to `pdf-sec` (`pdf-sec.exe` on Windows) and put it in a folder on your `PATH`, so the commands below work as written.

**macOS and Linux:**

```sh
# Example: Apple Silicon Mac, version 0.1.0. Use the file name you downloaded.
mv ~/Downloads/pdf-sec-v0.1.0-aarch64-apple-darwin pdf-sec
chmod +x pdf-sec                                  # make it executable
xattr -d com.apple.quarantine pdf-sec             # macOS only, see below
sudo mv pdf-sec /usr/local/bin/                   # or any folder on your PATH, such as ~/.local/bin
pdf-sec --version                                 # check: prints "pdf-sec 0.1.0"
```

The binaries are not signed by Apple, so macOS blocks a file downloaded in a browser until you remove the quarantine flag with `xattr`, as above.

**Windows (PowerShell):**

```powershell
# Example: x86_64, version 0.1.0. Use the file name you downloaded.
mkdir $HOME\bin -Force
Move-Item $HOME\Downloads\pdf-sec-v0.1.0-x86_64-pc-windows-msvc.exe $HOME\bin\pdf-sec.exe
[Environment]::SetEnvironmentVariable("Path", "$env:Path;$HOME\bin", "User")   # add to PATH
# Open a new terminal, then:
pdf-sec --version
```

Windows SmartScreen may warn about an unrecognized app the first time; choose **More info**, then **Run anyway**.

**Trying it without installing:** run the file by its path, for example `./pdf-sec-v0.1.0-aarch64-apple-darwin add test file.pdf`. Or set a temporary alias, which lasts until you close the terminal: `alias pdf-sec=./pdf-sec-v0.1.0-aarch64-apple-darwin` in zsh or bash, `Set-Alias pdf-sec .\pdf-sec-v0.1.0-x86_64-pc-windows-msvc.exe` in PowerShell.

**From source:** with Rust installed, `cargo install --path .` in this folder builds `pdf-sec` and puts it in `~/.cargo/bin`, which the Rust installer adds to your `PATH`.

## Usage

```
pdf-sec [OPTIONS] <ACTION> <PASSWORD> <INPUT>

Arguments:
  <ACTION>    What to do with the PDF's password [possible values: add, remove]
  <PASSWORD>  add: the new password to set. remove: the PDF's current password (user or owner)
  <INPUT>     Path to the PDF file

Options:
  -o, --output <FILE>    Output name/path (a bare name is placed next to the input)
  -s, --suffix <SUFFIX>  Suffix for the default output name [default: _protected for add, _unlocked for remove]
  -f, --force            Overwrite the output file if it exists
  -h, --help             Print help
  -V, --version          Print version
```

Running it with no arguments, or with missing arguments, prints this usage.

The examples assume `pdf-sec` is installed as described above. They use the sample files in the [sample_pdf](sample_pdf) folder and the password `test`:

```sh
# Add a password
pdf-sec add test sample_pdf/sample_unprotected.pdf                  # -> sample_pdf/sample_unprotected_protected.pdf
pdf-sec add test sample_pdf/sample_unprotected.pdf -o locked.pdf    # -> sample_pdf/locked.pdf
pdf-sec add test sample_pdf/sample_unprotected.pdf -s _secure       # -> sample_pdf/sample_unprotected_secure.pdf

# Remove it again
pdf-sec remove test sample_pdf/sample_unprotected_protected.pdf     # -> sample_pdf/sample_unprotected_protected_unlocked.pdf
pdf-sec remove test sample_pdf/locked.pdf -o unlocked.pdf           # -> sample_pdf/unlocked.pdf
```

Output files go in the same folder as the input file, including a plain file name given with `-o`. To write somewhere else, give `-o` a path, for example `-o out/locked.pdf`.

`sample_pdf/sample_protected.pdf` is an already protected file whose password is `test`, for trying `remove` directly.

The original file is never changed. A new file is written, and an existing output file is only replaced with `-f`.

Exit codes: `0` success, `1` error (wrong password, file not found, PDF already protected for `add` or not protected for `remove`, output already exists), `2` usage error.

If your password starts with `-`, put `--` before it, with any options before the `--`. Otherwise the password is read as an option:

```sh
pdf-sec add -o locked.pdf -- -secret sample_pdf/sample_unprotected.pdf
```

Note: a password passed on the command line can end up in your shell history.

## Building

### Local builds

```sh
cargo build --release      # current platform only -> target/release/pdf-sec
./scripts/build-all.sh     # all platforms (macOS host) -> dist/
```

`build-all.sh` needs a Mac, plus `brew install mingw-w64` for the Windows build. It writes these files to `dist/`, where `<version>` is the `version` in `Cargo.toml`:

| File in `dist/` | Platform |
|---|---|
| `pdf-sec-v<version>-aarch64-apple-darwin` | macOS, Apple Silicon (M1 and later) |
| `pdf-sec-v<version>-x86_64-apple-darwin` | macOS, Intel |
| `pdf-sec-v<version>-universal-apple-darwin` | macOS, both Apple Silicon and Intel (one file) |
| `pdf-sec-v<version>-x86_64-unknown-linux-musl` | Linux x86_64 (static, runs on any distribution) |
| `pdf-sec-v<version>-aarch64-unknown-linux-musl` | Linux arm64 (static, runs on any distribution) |
| `pdf-sec-v<version>-x86_64-pc-windows-gnu.exe` | Windows x86_64 |

### GitHub Actions builds

CI ([.github/workflows/release.yml](.github/workflows/release.yml)) builds every platform on native GitHub runners, but only when the version changes:

- To release, bump `version` in `Cargo.toml`, add a `## [<version>] - <date>` section to [CHANGELOG.md](CHANGELOG.md) in the same commit, and push to `main`. CI builds all platforms, then creates tag `v<version>` and a GitHub release with the binaries. That changelog section becomes the release notes.
- CI stops before building if the new version has no section in `CHANGELOG.md`. Check locally with `scripts/changelog-section.sh <version>`.
- Pushes that don't change the version don't run the builds.
- To build without a version bump, use **Run workflow** on the [Actions tab](../../actions/workflows/release.yml).

CI produces these files. Windows builds use the Microsoft toolchain, so their names end in `-msvc.exe`, and CI also builds Windows arm64:

| File | Platform |
|---|---|
| `pdf-sec-v<version>-aarch64-apple-darwin` | macOS, Apple Silicon |
| `pdf-sec-v<version>-x86_64-apple-darwin` | macOS, Intel |
| `pdf-sec-v<version>-universal-apple-darwin` | macOS, both Apple Silicon and Intel (one file) |
| `pdf-sec-v<version>-x86_64-unknown-linux-musl` | Linux x86_64 (static) |
| `pdf-sec-v<version>-aarch64-unknown-linux-musl` | Linux arm64 (static) |
| `pdf-sec-v<version>-x86_64-pc-windows-msvc.exe` | Windows x86_64 |
| `pdf-sec-v<version>-aarch64-pc-windows-msvc.exe` | Windows arm64 |

### Finding the files on GitHub

**After a release (version bump):** open the repository's [Releases page](../../releases), also linked under **Releases** on the right of the repository's main page. Each release, `pdf-sec v<version>`, lists the files above under **Assets**, together with the notes from `CHANGELOG.md`. Release files download directly, need no GitHub sign-in, and don't expire. This is the link to give to users.

**After a manual run (Run workflow, no new version):** no release is created. Open the [Actions tab](../../actions/workflows/release.yml), click the run, and scroll to **Artifacts** at the bottom of its summary page:

| Artifact | Contains |
|---|---|
| `pdf-sec-apple-darwin` | the three macOS files |
| `pdf-sec-x86_64-unknown-linux-musl` | Linux x86_64 |
| `pdf-sec-aarch64-unknown-linux-musl` | Linux arm64 |
| `pdf-sec-x86_64-pc-windows-msvc` | Windows x86_64 |
| `pdf-sec-aarch64-pc-windows-msvc` | Windows arm64 |

Artifacts download as zip files, need a GitHub sign-in, and are deleted after 90 days.

## Author

Anuradha Prasanna

## License

Copyright 2026 Anuradha Prasanna

Licensed under the [Apache License, Version 2.0](LICENSE). See [NOTICE](NOTICE).
