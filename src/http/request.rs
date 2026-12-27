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
