static KITCHEN_NET: &str = "kitchen_default";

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
}

#[derive(Subcommand)]
enum Command {
    Proxy,
    Router,
}

fn main() -> std::io::Result<()> {
    let cli = Cli::parse();

    match cli.cmd {
        Command::Proxy => {
            println!("Initializing in Proxy mode");
            let proxy = ProxyRouter::new(HashMap::new());
            proxy.listen()?;
            Ok(())
        }
        Command::Router => {
            println!("Initializing in Router mode");
            let containers = get_containers()?;
            let proxy_container = containers
                .iter()
                .find(|c| c.names.first().unwrap_or(&"".into()) == "/kitchen-web-1");

            match proxy_container {
                Some(proxy) => {
                    let nid = get_network_id(KITCHEN_NET)?.unwrap_or_else(|| {
                        eprintln!("Network not found");
                        std::process::exit(1);
                    });

                    connect_to_network(&nid, &proxy.id)?;

                    println!("{nid}");
                    Ok(())
                }
                None => {
                    eprintln!("The proxy container is not running");
                    std::process::exit(1);
                }
            }
        }
    }
}
