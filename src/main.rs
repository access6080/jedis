mod cli;
mod config;
mod error;
mod engine;
mod store;
mod messages;
mod server;
mod client;


use anyhow::Result;

fn main() -> Result<()> {
    let cli = cli::parse();
    let config = config::Config::from(cli)?;
    let mut engine = engine::Engine::new()?;

    engine.run(config)?;

    Ok(())
}
