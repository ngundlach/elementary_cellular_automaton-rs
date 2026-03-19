# eca_cli — Elementary Cellular Automaton

A command-line tool for simulating and visualizing [Elementary Cellular Automata](https://en.wikipedia.org/wiki/Elementary_cellular_automaton) in your terminal, because why not?

## Usage

```
eca_cli [OPTIONS]
```

### Options

| Flag           | Short | Default | Description                       |
| -------------- | ----- | ------- | --------------------------------- |
| `--width`      | `-w`  | `21`    | Number of cells per row           |
| `--rule`       | `-r`  | `30`    | Wolfram rule number (0–255)       |
| `--iterations` | `-i`  | `30`    | Number of generations to simulate |
| `--silent`     | `-s`  | `false` | Suppress terminal output          |

### Examples

Run the default simulation (Rule 30, 21 wide, 30 iterations):

```
eca_cli
```

Classic Rule 90, wider grid:

```
eca_cli --rule 90 --width 79 --iterations 40
```

Rule 110 (known to be Turing complete):

```
eca_cli -r 110 -w 79 -i 40
```

Benchmark without rendering:

```
eca_cli --silent --iterations 100000
```

## Output

Live cells are rendered as `■` and dead cells as `□`:

![Output](./assets/eca_cli.gif)

## Building

Requires [Rust](https://rustup.rs/) (stable).

```
cargo build --release
```

The binary will be available at `target/release/eca_cli`.
