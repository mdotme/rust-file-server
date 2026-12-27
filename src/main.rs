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
            let mut request: Vec<u8> = vec![];
            let mut buf = [0u8; 1024];
            let mut prev = 0;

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

                request.extend_from_slice(&buf[..n]);

                if !request[prev..].windows(4).any(|w| w == b"\r\n\r\n") {
                    prev = request.len().saturating_sub(3);
                    continue;
                }

                match Request::parse(request) {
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
                };

                break;
            }
        });
    }
}
