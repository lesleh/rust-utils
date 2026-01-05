use clap::Parser;

#[derive(Parser)]
struct Args {
    /// Height of the Christmas tree
    #[arg(long, default_value_t = 8, value_parser = clap::value_parser!(u8).range(1..=25))]
    height: u8,
}

fn print_tree(height: u8) {
    for i in 0..height {
        let spaces = height - 1 - i;
        let stars = 1 + 2 * i;
        println!(
            "{}{}",
            " ".repeat(spaces as usize),
            "*".repeat(stars as usize)
        );
    }
    println!("{}|", " ".repeat((height - 1) as usize));
}

fn main() {
    let args = Args::parse();
    print_tree(args.height);
}
