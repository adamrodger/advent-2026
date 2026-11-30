# Advent of Code 2026

Rust solutions for [Advent of Code 2026](https://adventofcode.com/2026), using
[`aoc-runner`](https://crates.io/crates/aoc-runner) and
[`cargo-aoc`](https://crates.io/crates/cargo-aoc).

## Setup

Install Rust, `git-crypt`, and the AoC command-line runner:

```sh
sude apt install git-crypt
cargo install cargo-aoc
```

Set your Advent of Code session token once with `cargo-aoc`:

```sh
cargo aoc credentials your-session-token
```

Then scaffold a day (the script downloads its input with `cargo-aoc`, creates a
two-digit module, and registers the module in `src/lib.rs`):

```sh
./start-day.sh 1
```

The generated part functions are marked with `#[aoc]`. Replace their
implementations and the example tests with the puzzle solutions. Run a
solution with `cargo aoc -d 1`, or run tests with `cargo test`.

Inputs are saved under `input/2026/` in the path format expected by
`cargo-aoc`, and encrypted when committed using `git-crypt`.

## Encrypted inputs

You must have the base64 encoded `git-crypt` key to view the inputs in this
repository.

Initialise `git-crypt` once in this repository before committing any inputs:

```sh
echo 'my base64 encoded key' | base64 --decode | git crypt unlock -
```

Use the encoded value as the `GIT_CRYPT_KEY` GitHub Actions secret. Don't
commit or share the key in the repository.
