use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use kant0_tei_to_md::cli::{self, Paths};

#[derive(Parser)]
#[command(about = "DTA TEI of Kant's 1781 Critik der reinen Vernunft to curated md_reviewed")]
struct Args {
    #[arg(long, default_value = "assets/kant0/raw/kant_rvernunft_1781.xml")]
    input: PathBuf,
    #[arg(long, default_value = "assets/kant0/curated")]
    tables: PathBuf,
    #[arg(long, default_value = "assets/kant1/curated/md_reviewed")]
    kant1: PathBuf,
    #[arg(long, default_value = "assets/kant0/curated/md_reviewed")]
    out: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Pages,
    Scan,
    Tables,
    Emit,
    Verify,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let paths = Paths {
        input: args.input,
        tables: args.tables,
        kant1: args.kant1,
        out: args.out,
    };
    let result = match args.command {
        Command::Pages => cli::cmd_pages(&paths),
        Command::Scan => cli::cmd_scan(&paths),
        Command::Tables => cli::cmd_tables(&paths),
        Command::Emit => cli::cmd_emit(&paths),
        Command::Verify => cli::cmd_verify(&paths),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
