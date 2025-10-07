# Maze Solver (Rust)

A small Rust project that generates a random maze and finds a solution path with BFS. The program prints the generated maze and the maze with the solution path to the terminal.

## Prerequisites

- Rust toolchain (stable) with `cargo` installed. Install from https://rustup.rs if needed.

## Build

From the repository root:

```bash
cargo build
```

## Run

```bash
cargo run --quiet
```

The program prints a generated maze (Start = `S`, End = `E`, walls as `█`) and then the same maze with the solution path marked using `·` characters. It also prints the solution path length.

## Files

- `src/main.rs` — application entry point; constructs the maze, runs generation, displays the maze, and runs BFS to find the path.
- `src/maze/mod.rs` — `Maze` type and maze generation logic. Also exports the `display` and `solver` modules.
- `src/maze/display.rs` — simple ASCII display helper used by `main`.
- `src/maze/solver.rs` — BFS solver that returns the path as `Vec<(usize, usize)>`.

## License

MIT — feel free to use and modify.
