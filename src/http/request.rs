use core::fmt;
use std::str::{Lines, from_utf8};

use crate::http::Method;

#[derive(Debug, PartialEq)]
pub enum ParseError {
    MissingMethod,
    MissingPath,
    MissingVersion,
    MalformedRequestLine,
    MalformedRequest,
    MalformedHeader,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::MissingMethod => write!(f, "method is missing"),
            ParseError::MissingPath => write!(f, "path is missing"),
            ParseError::MissingVersion => write!(f, "version is missing"),
            ParseError::MalformedRequestLine => write!(f, "request line is malformed or invalid"),
            ParseError::MalformedRequest => write!(f, "request is malformed or invalid"),
            ParseError::MalformedHeader => write!(f, "request header is malformed or invalid"),
        }
    }
}

impl std::error::Error for ParseError {}

type Headers = Vec<(String, String)>;

#[derive(Debug)]
pub struct Request {
    pub method: Method,
    pub path: String,
    pub headers: Headers,
}

impl Request {
    fn parse_first_line(line: &str) -> Result<(&str, &str, &str), ParseError> {
        let first_line: Vec<&str> = line.split(" ").collect();

        if first_line.len() != 3 {
            return Err(ParseError::MalformedRequestLine);
        }

        let version = first_line[2];
        // TODO: Lossy check we need to validate the version numbers too maybe
        if !version.starts_with("HTTP/") {
            return Err(ParseError::MissingVersion);
        }

        Ok((first_line[0], first_line[1], first_line[2]))
    }

    fn parse_headers(lines: Lines) -> Result<Headers, ParseError> {
        let mut headers: Headers = vec![];

        for line in lines {
            if let Some((key, val)) = line.split_once(':') {
                headers.push((key.to_string(), val.trim().to_string()));
            } else {
                return Err(ParseError::MalformedHeader);
            }
        }

        Ok(headers)
    }

    pub fn parse(buf: Vec<u8>) -> Result<Request, ParseError> {
        let Ok(text) = from_utf8(&buf) else {
            return Err(ParseError::MalformedRequest);
        };
        let text = text.trim();
        let mut lines = text.lines();
        let Some(first_line) = lines.next() else {
            return Err(ParseError::MalformedRequestLine);
        };

        let (method, path, _version) = Request::parse_first_line(first_line)?;
        let headers = Request::parse_headers(lines)?;

        Ok(Request {
            method: Method::new(method),
            path: String::from(path),
            headers,
        })
    }
}

// Tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse() {
        let input: Vec<u8> = Vec::from(
            "GET / HTTP/1.1\r
Host: localhost:7878
User-Agent: Mozilla/5.0 (Macintosh; Intel Mac OS X 10.15; rv:99.0) Gecko/20100101 Firefox/99.0
Accept: text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,*/*;q=0.8
Accept-Language: en-US,en;q=0.5
Accept-Encoding: gzip, deflate, br
DNT: 1
Connection: keep-alive
Upgrade-Insecure-Requests: 1
Sec-Fetch-Site: none
Sec-Fetch-User: ?1
Cache-Control: max-age=0\r\n\r\n",
        );

        let result = Request::parse(input).expect("should parse");
        assert_eq!(result.method, Method::Get);
        assert_eq!(result.path, "/");
        assert_eq!(
            result.headers.first().expect("headers should have host"),
            &("Host".to_string(), "localhost:7878".to_string())
        );
    }

    #[test]
    fn rejects_missing_version() {
        let input: Vec<u8> = Vec::from(
            "GET /\r
Host: localhost:7878
Priority: u=0, i\r\n\r\n",
        );

        let result = Request::parse(input).unwrap_err();
        assert_eq!(result, ParseError::MalformedRequestLine)
    }

    #[test]
    fn rejects_malformed_headers() {
        let input: Vec<u8> = Vec::from(
            "GET / HTTP/1.1\r
Host: localhost:7878
Priority u=0, i\r\n\r\n",
        );

        let result = Request::parse(input).unwrap_err();
        assert_eq!(result, ParseError::MalformedHeader)
    }

    #[test]
    fn rejects_empty_request() {
        let input: Vec<u8> = vec![];
        assert!(Request::parse(input).is_err())
    }
}
