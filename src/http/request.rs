use core::fmt;
use std::str::from_utf8;

use crate::http::Method;

#[derive(Debug, PartialEq)]
pub enum ParseError {
    MissingMethod,
    MissingPath,
    MissingVersion,
    MalformedRequestLine,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::MissingMethod => write!(f, "method is missing"),
            ParseError::MissingPath => write!(f, "path is missing"),
            ParseError::MissingVersion => write!(f, "version is missing"),
            ParseError::MalformedRequestLine => write!(f, "request line is malformed or invalid"),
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
    fn parse_first_line(buf: &[u8]) -> Result<(&str, &str, &str), ParseError> {
        let first_line = buf.iter().position(|&b| b == b'\n').unwrap_or(buf.len());
        let Ok(first_line) = from_utf8(&buf[..first_line]) else {
            return Err(ParseError::MalformedRequestLine);
        };
        let first_line_parts: Vec<&str> = first_line.split(" ").collect();

        if first_line_parts.len() != 3 {
            return Err(ParseError::MalformedRequestLine);
        }

        let version = first_line_parts[2];
        // TODO: Lossy check we need to validate the version numbers too maybe
        if !version.starts_with("HTTP/") {
            return Err(ParseError::MissingVersion);
        }

        Ok((
            first_line_parts[0],
            first_line_parts[1],
            first_line_parts[2],
        ))
    }

    // fn parse_headers(buf: &[u8]) -> Result<Headers, ParseError> {}

    pub fn parse(buf: Vec<u8>) -> Result<Request, ParseError> {
        let (method, path, _version) = Request::parse_first_line(&buf)?;

        Ok(Request {
            method: Method::new(method),
            path: String::from(path),
            headers: vec![],
        })
    }
}
