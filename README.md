# Advent of Code

Solutions for yearly [Advent of Code](https://adventofcode.com/) puzzles, used to learn and practice new programming languages.

## Years

| Year | Language | Toolchain |
| ---- | -------- | --------- |
| 2026 | Rust     | [mise](https://mise.jdx.dev/) (`2026/mise.toml`) |

## Structure

Each year has its own directory with one project per day:

```text
<year>/
├── mise.toml
└── day-<n>/
    ├── input/   # Puzzle inputs (gitignored)
    └── src/
```

## Running

```bash
cd 2026/day-1
cargo run
```

> Puzzle inputs are excluded from version control in accordance with Advent of Code guidelines. Place your input files under `day-<n>/input/`.
