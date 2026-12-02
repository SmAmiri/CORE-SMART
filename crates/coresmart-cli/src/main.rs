//! Entry point of the `coresmart` binary.

use clap::Parser;

fn main() {
    let cli = coresmart_cli::Cli::parse();
    std::process::exit(coresmart_cli::run(cli));
}
