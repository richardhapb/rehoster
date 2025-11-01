use std::{
    collections::HashMap,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    thread::spawn,
};

#[derive(Debug, Clone)]
pub struct ProxyRouter {
    #[allow(dead_code)]
    hosts: HashMap<String, (u16, u16)>,
}

impl ProxyRouter {
    pub fn new(hosts: HashMap<String, (u16, u16)>) -> Self {
        Self { hosts }
    }

    pub fn listen(&self) -> std::io::Result<()> {
        let mut jobs = Vec::new();

        for (host, (dst, srv)) in self.hosts.clone().into_iter() {
            let inner_host = host.clone();
            let inner_self = self.clone(); // TODO: how I can avoid to clone this?
            let job = spawn(move || {
                inner_self.handle_connection(&inner_host, dst, srv);
            });
            jobs.push(job);
        }

        for job in jobs {
            job.join().expect("thread should exit properly");
        }

        Ok(())
    }

    fn handle_connection(&self, host: &str, dst: u16, srv: u16) {
        let listener = TcpListener::bind(format!("0.0.0.0:{srv}")).expect("Bind to socket");
        println!("Listening on 0.0.0.0:{srv} for {host}");

        for stream in listener.incoming() {
            let mut client = stream.expect("Accept failed");
            let mut server =
                TcpStream::connect(format!("{}:{}", host, dst)).expect("Connect to backend");

            let addr = client.peer_addr().unwrap();
            println!("Connected: {addr}");

            let mut client_clone = client.try_clone().expect("Clone stream");
            let mut server_clone = server.try_clone().expect("Clone stream");

            // Client -> Server
            spawn(move || {
                let mut buf = [0u8; 4096];
                loop {
                    match client.read(&mut buf) {
                        Ok(0) => {
                            println!("[{addr}] Client closed connection");
                            let _ = server.shutdown(std::net::Shutdown::Write);
                            break;
                        }
                        Ok(n) => {
                            println!(
                                "[{addr}] Client -> Server: {} content: {}",
                                n,
                                String::from_utf8_lossy(&buf[..n])
                            );
                            if let Err(e) = server.write_all(&buf[..n]) {
                                println!("[{addr}] Failed to write to server: {e}");
                                break;
                            }
                        }
                        Err(e) => {
                            println!("[{addr}] Client read error: {e}");
                            break;
                        }
                    }
                }
            });

            // Server -> Client
            spawn(move || {
                let mut buf = [0u8; 4096];
                loop {
                    match server_clone.read(&mut buf) {
                        Ok(0) => break,
                        Ok(n) => {
                            println!("Received from server {n} bytes");
                            println!("Content: {}", String::from_utf8_lossy(&buf));
                            if client_clone.write_all(&buf[..n]).is_err() {
                                break;
                            }
                        }
                        Err(_) => break,
                    }
                }
            });
        }
    }
}
