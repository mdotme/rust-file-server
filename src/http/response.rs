#[derive(Debug)]
pub struct Response {
    pub status: Status,
    pub headers: Vec<(String, String)>,
}

impl Response {
    pub fn new(status: Status) -> Self {
        Self {
            status,
            headers: vec![],
        }
    }

    pub fn header(mut self, key: &str, value: &str) -> Self {
        self.headers.push((key.to_string(), value.to_string()));
        self
    }

    pub fn to_head(&self) -> String {
        let mut res = String::from("HTTP/1.1 ");
        res.push_str(&self.status.to_string());
        res.push_str("\r\n");

        for (key, val) in &self.headers {
            res.push_str(key);
            res.push_str(": ");
            res.push_str(val);
            res.push_str("\r\n");
        }

        res.push_str("\r\n");
        res
    }

    pub fn error(status: Status) -> String {
        Response::new(status)
            .header("Content-Length", "0")
            .header("Connection", "close")
            .to_head()
    }
}

#[derive(Debug, PartialEq)]
pub enum Status {
    // 200-
    Ok,
    // 400-
    BadRequest,
    NotFound,
    // 500-
    NotImplemented,
}

impl Status {
    pub fn code(&self) -> u16 {
        match self {
            Status::Ok => 200,
            Status::BadRequest => 400,
            Status::NotFound => 404,
            Status::NotImplemented => 501,
        }
    }

    pub fn message(&self) -> &'static str {
        match self {
            Status::Ok => "OK",
            Status::BadRequest => "Bad Request",
            Status::NotFound => "Not Found",
            Status::NotImplemented => "Not Implemented",
        }
    }
}

impl std::fmt::Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.code(), self.message())
    }
}

// Tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_head_has_status_line_only() {
        let res = Response::new(Status::Ok);
        assert_eq!(res.to_head(), "HTTP/1.1 200 OK\r\n\r\n");

        let res = Response::new(Status::NotFound);
        assert_eq!(res.to_head(), "HTTP/1.1 404 Not Found\r\n\r\n");
    }

    #[test]
    fn to_head_includes_headers() {
        let res = Response::new(Status::Ok)
            .header("Content-Length", "99")
            .header("Content-Type", "text/plain; charset=utf-8");
        assert_eq!(
            res.to_head(),
            "HTTP/1.1 200 OK\r
Content-Length: 99\r
Content-Type: text/plain; charset=utf-8\r\n\r\n"
        )
    }

    #[test]
    fn error_default_headeres() {
        let res = Response::error(Status::BadRequest);
        assert_eq!(
            res,
            "HTTP/1.1 400 Bad Request\r
Content-Length: 0\r
Connection: close\r\n\r\n"
        )
    }

    #[test]
    fn status_formats_code_and_message() {
        let status = Status::Ok;
        assert_eq!(status.code(), 200);
        assert_eq!(status.message(), "OK");
        assert_eq!(status.to_string(), "200 OK");

        let status = Status::NotFound;
        assert_eq!(status.code(), 404);
        assert_eq!(status.message(), "Not Found");
        assert_eq!(status.to_string(), "404 Not Found");
    }
}
