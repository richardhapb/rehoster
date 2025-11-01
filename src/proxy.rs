use std::{collections::HashMap, io::Read, net::TcpListener};

pub struct ProxyRouter {
    #[allow(dead_code)]
    hosts: HashMap<String, u16>,
}

impl ProxyRouter {
    pub fn new(hosts: HashMap<String, u16>) -> Self {
        Self { hosts }
    }

    pub fn listen(&self) -> std::io::Result<()> {
        let b = "0.0.0.0:9999";
        let stream = TcpListener::bind(b)?;
        println!("Listening in {b}");
        loop {
            let (mut stream, addr) = stream.accept()?;

            println!("Connected: {addr}");

            loop {
                let mut buf = Vec::new();
                match stream.read(&mut buf) {
                    Ok(0) => break, // Connection closed
                    Ok(n) => {
                        // Read the response and redirect
                        println!("Received {n} bytes");
                        println!("{}", String::from_utf8_lossy(&buf));
                    }
                    Err(e) => {
                        eprintln!("{e}");
                        break;
                    }
                }
            }
        }
    }
}
