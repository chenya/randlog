use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "randlog")]
#[command(about = "Generate random log file", long_about = None)]
pub struct Cli {
    /// Number of log lines to generate
    #[arg(short = 'n', long, default_value = "1000")]
    pub lines: u32,

    /// Output file path (use '-' for stdout)
    #[arg(short, long, default_value = "-")]
    pub output: String,

    /// IP Addresses range
    #[arg(long, default_value = "0.0.0.0/0")]
    pub ip_range: String,

    /// Number of IP addresses to pick up from range
    #[arg(long, default_value = "100")]
    pub num_ips: u32,

    /// Use random weighted distribution
    #[arg(long)]
    pub weighted: bool,
}
