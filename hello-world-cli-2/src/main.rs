use clap::Parser;

/// A simple command-line interface application built in Rust that greets the user by a provided name.
#[derive(Parser, Debug)]
#[command(author, version, about = "A simple CLI application that greets the user by a provided name.", long_about = None)]
struct Cli {
    /// The name to greet
    #[arg(short, long)]
    name: String,
}

fn main() {
    let cli = Cli::parse();

    println!("Hello, {}!", cli.name);
}
