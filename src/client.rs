use std::net::TcpStream;
use anyhow::Result;
use crate::messages::Message;

pub struct Client {
    address: String,
}

impl Client {
    pub fn new(address: &str, port: &str) -> Self {
        Self {
            address: format!("{}:{}", address, port),
        }
    }

    pub fn send(&self, message: &Message) -> Result<()> {
        let mut stream = TcpStream::connect(&self.address)?;
        Ok(bincode::serialize_into(&mut stream, message)?)
    }
}
