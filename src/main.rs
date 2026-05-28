//! `td` — a modern tcpdump in Rust.
//!
//! Phase 2 deliverable. This is a placeholder skeleton; see DESIGN.md & ROADMAP.md.

use anyhow::Result;
use clap::Parser;

/// `td` — a modern tcpdump in Rust.
#[derive(Parser, Debug)]
#[command(name = "td", version, about)]
struct Cli {
    /// Network interface to capture from. Use `any` for all interfaces (Linux).
    #[arg(short = 'i', long, default_value = "any")]
    iface: String,

    /// Optional tcpdump-style BPF filter (e.g. "tcp port 443").
    filter: Option<String>,

    /// Output format: human (default), json, ndjson, pcapng.
    #[arg(short = 'o', long, default_value = "human")]
    output: String,

    /// Write captured packets to a pcapng file.
    #[arg(short = 'w', long)]
    write: Option<String>,

    /// Read packets from a pcap/pcapng file instead of live capture.
    #[arg(short = 'r', long)]
    read: Option<String>,

    /// Decrypt TLS using SSLKEYLOGFILE (also embeds keylog into pcapng DSB).
    #[arg(long)]
    tls: bool,

    /// Override the keylog file path.
    #[arg(long, env = "SSLKEYLOGFILE")]
    keylog: Option<String>,

    /// Run with a TUI live-view.
    #[arg(long)]
    tui: bool,

    /// Verbose diagnostics.
    #[arg(short = 'v', long, action = clap::ArgAction::Count)]
    verbose: u8,
}

#[tokio::main]
async fn main() -> Result<()> {
    let _cli = Cli::parse();
    anyhow::bail!("td: not yet implemented. Phase 2 deliverable. See ROADMAP.md.")
}
