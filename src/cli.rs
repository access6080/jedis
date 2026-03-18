use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "jedis", about, version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    // Server Commands
    /// Start the jedis database server
    Start,

    /// Stop the jedis database server
    Stop,

    /// Check if the jedis server is running
    Status,

    // Operation Commands
    /// Get a value from the store with the given key
    Get {
        /// The key of the value you want to retrieve
        key: String,
    },

    /// Add or Update the value of the given key
    Set {
        /// The key of the value you are setting or saving
        key: String,

        /// The value you are saving or updating
        value: String,
    },

    /// Delete a value from the store with given key
    Delete {
        /// The key of the value you want to delete
        key: String,
    },

    /// List all key, value pairs in the database
    List,

    #[command(hide = true)]
    Serve,
}


pub fn parse() -> Cli {
     Cli::parse()
}