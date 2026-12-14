# Changelog

All notable changes to this project are documented in this file.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project uses [Semantic Versioning](https://semver.org/).

Every release needs a section here: when you bump `version` in `Cargo.toml`, add a `## [<version>] - <date>` section in the same commit. The release build fails without it, and the section becomes the GitHub release notes.

## [0.1.0] - 2026-12-15

First public release.

### Added

- `pdf-sec add <PASSWORD> <INPUT>`: protect an unprotected PDF with a password, using AES-256 encryption.
- `pdf-sec remove <PASSWORD> <INPUT>`: remove the password from a PDF when you know its current password (user or owner password).
- Writes the result next to the input file with a `_protected` or `_unlocked` suffix. `-o` sets a custom output name, `-s` a custom suffix, and `-f` overwrites an existing file.
- Prints the argument list and usage when run with no arguments or with missing arguments.
- Prebuilt binaries for macOS (Apple Silicon, Intel and universal), Linux (x86_64 and arm64, statically linked) and Windows (x86_64 and arm64).
