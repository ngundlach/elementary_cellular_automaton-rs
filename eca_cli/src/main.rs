use clap::Parser;
use eca_core::ElementaryCellularAutomaton;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// The width of the Elementary Cellular Automaton
    #[arg(short, long, default_value_t = 21)]
    width: usize,
    /// The rule of the Elementary Cellular Automaton
    #[arg(short, long, default_value_t = 30)]
    rule: u8,
    /// The number of iterations or the height of the Elementary Cellular Automaton
    #[arg(short, long, default_value_t = 30)]
    iterations: usize,
    /// Don't render the output to the terminal
    #[arg(short, long, default_value_t = false)]
    silent: bool,
}

fn main() {
    let args = Args::parse();
    let mut automaton = ElementaryCellularAutomaton::new(args.rule, args.width);
    for _ in 0..args.iterations {
        if !args.silent {
            for v in automaton.get_current_gen() {
                match v {
                    1 => print!("\u{25A0}"),
                    _ => print!("\u{25A1}"),
                }
            }
            println!();
        }
        automaton.create_next_gen();
    }
}
