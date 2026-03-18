use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use anyhow::Result;
use bincode::deserialize_from;
use crate::messages::{Message, MessageType};
pub(crate) struct Server<'a> {
    pub port: &'a str,
    pub address: &'a str,
    pub(crate) path: PathBuf

}


impl Server<'_> {
    pub fn new() -> Result<Self> {
        // Check if a persistent store exists
        let path = dirs::data_dir()
            .ok_or_else(|| anyhow::anyhow!("No data directory found"))?
            .join("jedis").join("store.json");


        Ok(Self {
            port: "1134",
            address: "127.0.0.1",
            path
        })
    }


    pub fn start(&self) -> Result<()> {
        let server_addr = format!("{}:{}", self.address, self.port);
        let listener = TcpListener::bind(server_addr)?;

        println!("Jedis Server started successfully");
        for stream in listener.incoming() {
            if let Ok(stream) = stream {
                self.handle_client(stream)?;
            }
        }
        Ok(())
    }

    fn handle_client(&self, stream: TcpStream) -> Result<()> {
       loop {
           match deserialize_from::<&TcpStream, Message>(&stream) {
               Ok(msg) => {
                   match msg.r#type {
                       MessageType::Stop => {
                           println!("Jedis server stopped");
                           std::process::exit(0);
                       },
                       MessageType::Save => {
                           if let Some(data) = msg.payload {
                               if let Some(parent) = self.path.parent() {
                                   std::fs::create_dir_all(parent)?;
                               }
                               let json = serde_json::to_string(&data)?;
                               std::fs::write(&self.path, json)?;
                           }
                       }
                   }
               }
               Err(e) => {
                   eprintln!("Connection closed or error: {}", e);
                   break;
               }
           }
       }
       Ok(())
    }
}
