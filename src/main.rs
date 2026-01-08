mod cli;
mod error;
mod generator;
mod log_line;
mod models;

use crate::error::RandLogError;
use clap::Parser;
use cli::Cli;
use generator::LogGenerator;

fn main() -> Result<(), RandLogError> {
    let cli = Cli::parse();

    let path = cli.output.as_str();
    let lines = cli.lines;
    let iprange = cli.ip_range.as_str();
    let num_ips = cli.num_ips;
    let weighted = cli.weighted;

    let mut loggenerator = LogGenerator::new(num_ips, iprange, weighted)?;
    loggenerator.write_to_file(path, lines)?;

    Ok(())
}
