use crate::cli::{Cli, Command};
use anyhow::Result;
pub struct Config {
    pub operation: Operation,
    pub key: Option<String>,
    pub value: Option<String>,
}

pub enum Operation {
    Start,
    Serve,
    Stop,
    Status,
    Get,
    Set,
    List,
    Delete,
}


impl Config {
    pub fn from(cli: Cli) -> Result<Self> {
        match cli.command {
            Command::Start => {
                Ok(Self {
                    operation: Operation::Start,
                    key: None,
                    value: None,
                })
            }
            Command::Stop => {
                Ok(Self {
                    operation: Operation::Stop,
                    key: None,
                    value: None,
                })
            }
            Command::Get { key } => {
                Ok(Self {
                    operation: Operation::Get,
                    key: Some(key),
                    value: None,
                })
            }
            Command::Set { key, value } => {
                Ok(Self {
                    operation: Operation::Set,
                    key: Some(key),
                    value: Some(value),
                })
            }
            Command::Delete { key } => {
                Ok(Self {
                    operation: Operation::Delete,
                    key: Some(key),
                    value: None,
                })
            }
            Command::List => {
                Ok(Self {
                    operation: Operation::List,
                    key: None,
                    value: None,
                })
            }
            Command::Serve => {
                Ok(Self {
                    operation: Operation::Serve,
                    key: None,
                    value: None,
                })
            }
            Command::Status => {
                Ok(Self {
                    operation: Operation::Status,
                    key: None,
                    value: None,
                })

            }
        }
    }
}