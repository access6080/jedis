use std::collections::HashMap;
use std::net::SocketAddr;
use std::time::Duration;
use crate::client::Client;
use crate::config::{Config, Operation};
use anyhow::Result;
use crate::messages::{MessageType, Message};
use crate::store::Store;
use crate::server::Server;

pub struct Engine<'a> {
    store: Store,
    server: Server<'a>,
    client: Client,
}

impl Engine<'_> {

    pub fn new() -> Result<Self> {
        let server = Server::new()?;
        let client = Client::new(server.address, server.port);

        let store = if server.path.exists() {
            let data = std::fs::read_to_string(&server.path)?;
            let map: HashMap<String, String> = serde_json::from_str(&data)?;
            Store::load(map)
        } else {
            Ok(Store::new())
        };

        Ok(Self {
            store: store?,
            server,
            client,
        })
    }

    pub fn run(&mut self, config: Config) -> Result<()> {
        let requires_server = matches!(
            config.operation,
            Operation::Get | Operation::Set | Operation::Delete | Operation::List
        );

        if requires_server && !self.check_server_status()? {
            eprintln!("Error: Jedis server is not running. Start it with `jedis start`.");
            return Ok(());
        }

        match config.operation {
            Operation::Start  => self.process_start_operation()?,
            Operation::Serve  => self.process_serve_operation()?,
            Operation::Stop   => self.process_stop_operation()?,
            Operation::Get    => self.process_get_operation(&config.key)?,
            Operation::Set    => {
                self.process_set_operation(&config.key, &config.value)?;
                self.process_save_operation()?;
            }
            Operation::Delete => {
                self.process_delete_operation(&config.key)?;
                self.process_save_operation()?;
            }
            Operation::List   => self.process_list_operation()?,
            Operation::Status => self.process_status_operation()?,
        }

        Ok(())
    }

    fn send_to_server(&self, message: MessageType) -> Result<()> {
        match message {
            MessageType::Stop => {
                let msg = Message { r#type: MessageType::Stop, payload: None };
                self.client.send(&msg)
            }
            MessageType::Save => {
                let msg = Message { r#type: MessageType::Save, payload: Some(self.store.db.clone()) };
                self.client.send(&msg)
            }
        }
    }

    fn process_start_operation(&self) -> Result<()> {
        let current_exe = std::env::current_exe()?;
        std::process::Command::new(current_exe)
            .arg("serve")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()?;
        println!("Jedis server started");
        Ok(())
    }

    fn process_serve_operation(&self) -> Result<()> {
        self.server.start()
    }

    fn process_stop_operation(&self) -> Result<()> {
        self.send_to_server(MessageType::Stop)
    }

    fn process_get_operation(&self, key: &Option<String>) -> Result<()> {
        if let Some(key) = key {
            match self.store.get(key) {
                Ok(s) => println!("{}", s),
                Err(e) => eprintln!("Error: {}", e),
            }
        }
        Ok(())
    }

    fn process_set_operation(&mut self, key: &Option<String>, value: &Option<String>) -> Result<()> {
        if let (Some(key), Some(val)) = (key, value) {
            let res = self.store.set(key.to_string(), val.to_string());
            println!("{}", res);
        }
        Ok(())
    }

    fn process_list_operation(&self) -> Result<()> {
        let store_list = self.store.list();
        for tup in store_list {
            println!("{} -> {}", tup.0, tup.1);
        }
        Ok(())
    }

    fn process_delete_operation(&mut self, key: &Option<String>) -> Result<()> {
        if let Some(key) = key {
            let res = self.store.remove(key.to_string());
            println!("{}", res);
        }
        Ok(())
    }

    fn process_save_operation(&self) -> Result<()> {
        self.send_to_server(MessageType::Save)
    }

    fn process_status_operation(&self) -> Result<()> {
        if self.check_server_status()? {
            println!("Server is running");
        } else {
            println!("Server is stopped\n run jedis start to start the server");
        }
        Ok(())
    }

    fn check_server_status(&self) -> Result<bool> {
        let timeout = Duration::from_secs(1);
        let soc_addr = SocketAddr::new(
            self.server.address.parse()?,
            self.server.port.parse()?,
        );
        match std::net::TcpStream::connect_timeout(&soc_addr, timeout) {
            Ok(_) => Ok(true),
            Err(_) => Ok(false),
        }
    }
}
