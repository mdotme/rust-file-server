use tokio::{
    fs::File,
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};

use crate::{
    content_type::content_type,
    http::{Method, Request, Response, Status},
    resolve_path::resolve_path,
};

pub async fn handle_connection(mut socket: TcpStream) -> std::io::Result<()> {
    let mut request: Vec<u8> = vec![];
    let mut buf = [0u8; 1024];
    let mut prev = 0;

    loop {
        let n = match socket.read(&mut buf).await {
            // socket closed
            Ok(0) => return Ok(()),
            Ok(n) => n,
            Err(e) => {
                eprintln!("failed to read from socket; err = {:?}", e);
                return Ok(());
            }
        };

        request.extend_from_slice(&buf[..n]);

        if !request[prev..].windows(4).any(|w| w == b"\r\n\r\n") {
            prev = request.len().saturating_sub(3);
            continue;
        }

        match Request::parse(request) {
            Ok(
                req @ Request {
                    method: Method::Get,
                    ..
                },
            ) => {
                // FIX: Get root path from arguments
                let Some(path) = resolve_path(&std::env::current_dir().unwrap(), &req.path) else {
                    socket
                        .write_all(Response::error(Status::NotFound).as_bytes())
                        .await?;
                    return Ok(());
                };

                match File::open(&path).await {
                    Ok(mut file) => {
                        let len = file.metadata().await?.len();
                        let res = Response::new(Status::Ok)
                            .header("Content-Length", &len.to_string())
                            .header("Content-Type", content_type(&path))
                            .header("Connection", "close");
                        socket.write_all(res.to_head().as_bytes()).await?;
                        tokio::io::copy(&mut file, &mut socket).await?;
                    }
                    Err(_) => {
                        socket
                            .write_all(Response::error(Status::NotFound).as_bytes())
                            .await?;
                    }
                };

                let contents = format!("Path: {}", req.path);
                let mut res = Response::new(Status::Ok)
                    .header("Content-Length", &contents.len().to_string())
                    .to_head();
                res += &contents;

                socket.write_all(res.as_bytes()).await?;
            }
            Ok(_) => {
                socket
                    .write_all(Response::error(Status::NotImplemented).as_bytes())
                    .await?;
            }
            Err(err) => {
                socket
                    .write_all(Response::error(Status::BadRequest).as_bytes())
                    .await?;
                return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, err));
            }
        };

        return Ok(());
    }
}
