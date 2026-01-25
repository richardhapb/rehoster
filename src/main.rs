mod docker;
mod proxy;

use std::collections::HashMap;

use clap::{Parser, Subcommand};
use docker::{connect_to_network, get_containers, get_network_id};
use proxy::ProxyRouter;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    cmd: Command,

    #[arg(short, long)]
    network: Option<String>,
}

#[derive(Subcommand)]
enum Command {
    Proxy,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.cmd {
        Command::Proxy => {
            println!("Initializing Router");
            let containers = get_containers()?;
            let proxy_container = containers
                .iter()
                .find(|c| c.names.first().unwrap_or(&"".into()) == "/rehoster-proxy-1");
            match proxy_container {
                Some(proxy) => {
                    let nid = get_network_id(&cli.network.unwrap_or(std::env::var("NETWORK")?))?
                        .unwrap_or_else(|| {
                            eprintln!("Network not found");
                            std::process::exit(1);
                        });

                    let response = connect_to_network(&nid, &proxy.id)?;
                    println!("Response: {}", String::from_utf8_lossy(&response));
                }
                None => {
                    eprintln!("The proxy container is not running");
                    std::process::exit(1);
                }
            }

            println!("Initializing the Proxy");
            let mut hosts = HashMap::new();
            hosts.insert("profile-service".into(), (8001, 9999));
            hosts.insert("db".into(), (5432, 9998));
            hosts.insert("cache-users".into(), (6379, 9997));
            hosts.insert("cache-default".into(), (6380, 9996));
            let proxy = ProxyRouter::new(hosts);
            proxy.listen()?;
        }
    }
    Ok(())
}
