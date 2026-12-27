use file_server::http::Request;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const CRLF: &str = "\r\n";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:7878").await?;

    loop {
        let (mut socket, _) = listener.accept().await?;

        tokio::spawn(async move {
            let mut buf = [0; 1024];

            loop {
                let n = match socket.read(&mut buf).await {
                    // socket closed
                    Ok(0) => return,
                    Ok(n) => n,
                    Err(e) => {
                        eprintln!("failed to read from socket; err = {:?}", e);
                        return;
                    }
                };

                match Request::parse(&buf[0..n]) {
                    Ok(req) => {
                        println!("{:?}", req);
                        let res = format!(
                            "HTTP/1.1 200 OK{CRLF}Content-Length: {}{CRLF}{CRLF}{}",
                            req.path.len(),
                            req.path
                        );
                        socket.write_all(res.as_bytes()).await.unwrap();
                    }
                    Err(err) => {
                        eprintln!("Invalid HTTP request: {}", err);
                    }
                }

                // println!("{}", req);
            }
        });
    }
}
