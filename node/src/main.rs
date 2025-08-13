//! Substrate Node Template CLI library.
#![warn(missing_docs)]

mod command;
mod rpc;
mod chain_spec;
mod cli;
mod service;

fn main() -> sc_cli::Result<()> {
    command::run()
}
