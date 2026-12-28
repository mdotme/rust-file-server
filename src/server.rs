use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
};

use crate::http::{Method, Request, Response, Status};

pub async fn handle_connection(mut socket: TcpStream) {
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
            Ok(
                req @ Request {
                    method: Method::Get,
                    ..
                },
            ) => {
                let contents = format!("Path: {}", req.path);
                let mut res = Response::new(Status::Ok)
                    .header("Content-Size", &contents.len().to_string())
                    .to_head();
                res += &contents;

                socket.write_all(res.as_bytes()).await.unwrap();
            }
            Ok(_) => {
                let res = Response::new(Status::NotImplemented);
                socket.write_all(res.to_head().as_bytes()).await.unwrap();
            }
            Err(err) => {
                let res = Response::new(Status::BadRequest);
                socket.write_all(res.to_head().as_bytes()).await.unwrap();
                eprintln!("Bad HTTP Request: {}", err);
            }
        };

        break;
    }
}
