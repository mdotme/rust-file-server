use std::sync::Arc;

use file_server::{
    config::{self, Command, Config},
    server::handle_connection,
};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    match Config::from_env() {
        Ok(Command::Run(conf)) => {
            let listener = TcpListener::bind(conf.bind).await?;
            println!("Serving HTTP on {} -> {}", conf.bind, conf.root.display());

            let conf = Arc::new(conf);

            loop {
                let (socket, _) = listener.accept().await?;

                let conf = Arc::clone(&conf);
                tokio::spawn(async move {
                    if let Err(err) = handle_connection(socket, &conf).await {
                        eprintln!("Encountered error while handling connection: {}", err)
                    }
                });
            }
        }
        Ok(Command::Help) => {
            println!("{}", config::HELP);
            std::process::exit(0);
        }
        Err(e) => {
            eprintln!("{}", e);
            std::process::exit(1)
        }
    }
}
