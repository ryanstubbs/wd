mod cli;
mod commands;
mod config;
mod report;

use std::process::ExitCode;

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();

    match cli::parse(&raw) {
        Ok(cli) => commands::run(cli),
        Err(err) => {
            eprintln!("wd: {err}");
            eprintln!();
            print!("{}", commands::usage());
            ExitCode::from(2)
        }
    }
}
