use std::{net::SocketAddr, path::PathBuf};

pub const HELP: &str = "\
usage: file-server [OPTIONS] <DIR>

Serve the files in DIR over HTTP. Requests are mapped onto DIR,
and a directory request falls back to its index.html.

Arguments:
  <DIR>                    directory to serve (required)

Options:
  --bind <ADDR>            address to listen on (default 127.0.0.1:7878)
  --include-hidden-files   also serve dotfiles such as .env
  -h, --help               print this help

Examples:
  file-server ./public
  file-server --bind 0.0.0.0:8000 ./public
  file-server --include-hidden-files ~/uploads";

#[derive(Debug)]
pub struct Config {
    pub root: PathBuf,
    pub bind: SocketAddr,
    pub include_hidden_files: bool,
}

impl Config {
    pub fn from_env() -> Result<Command, String> {
        Self::from_args(std::env::args().skip(1))
    }

    fn from_args(mut args: impl Iterator<Item = String>) -> Result<Command, String> {
        let mut root: Option<PathBuf> = None;
        let mut bind: SocketAddr = "127.0.0.1:7878".parse().unwrap();
        let mut include_hidden_files = false;

        while let Some(arg) = args.next() {
            match arg.as_str() {
                // --include-hidden-files
                "--include-hidden-files" => {
                    include_hidden_files = true;
                }
                // --help
                "--help" | "-h" => return Ok(Command::Help),
                // --bind <addr>
                "--bind" => {
                    let addr = args.next().ok_or_else(|| {
                        "--bind requires an address, e.g. --bind 127.0.0.1:7878".to_string()
                    })?;

                    bind = Config::parse_bind(&addr)?;
                }
                // --bind=<addr>
                other if other.starts_with("--bind=") => {
                    bind = Config::parse_bind(&other["--bind=".len()..])?;
                }
                // Any other unkown flags
                other if other.starts_with('-') => {
                    return Err(format!("unknown option: {other}"));
                }
                // Root directory
                other => {
                    let path = PathBuf::from(other)
                        .canonicalize()
                        .map_err(|e| format!("cannot use root {other}: {e}"))?;

                    if !path.is_dir() {
                        return Err(format!("root is not a directory: {}", path.display()));
                    }

                    root = Some(path)
                }
            }
        }

        let Some(root) = root else {
            return Err("missing root directory\nusage: file_server [--bind <addr>] [--include-hidden-files] <DIR>".to_string());
        };

        Ok(Command::Run(Config {
            root,
            bind,
            include_hidden_files,
        }))
    }

    fn parse_bind(addr: &str) -> Result<SocketAddr, String> {
        addr.parse()
            .map_err(|_| format!("invalid bind address: {addr}"))
    }
}

pub enum Command {
    Run(Config),
    Help,
}

// Tests
#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> impl Iterator<Item = String> {
        list.iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>()
            .into_iter()
    }

    fn run(list: &[&str]) -> Result<Config, String> {
        match Config::from_args(args(list))? {
            Command::Run(conf) => Ok(conf),
            Command::Help => Err("expected Run, got Help".to_string()),
        }
    }

    #[test]
    fn root_alone_uses_defaults() {
        let conf = run(&["."]).unwrap();
        assert!(conf.root.is_dir());
        assert_eq!(conf.bind, "127.0.0.1:7878".parse().unwrap());
        assert!(!conf.include_hidden_files);
    }

    #[test]
    fn bind_takes_separate_value() {
        let conf = run(&[".", "--bind", "0.0.0.0:8000"]).unwrap();
        assert_eq!(conf.bind, "0.0.0.0:8000".parse().unwrap());
    }

    #[test]
    fn bind_accepts_equals_form() {
        let conf = run(&["--bind=0.0.0.0:8000", "."]).unwrap();
        assert_eq!(conf.bind, "0.0.0.0:8000".parse().unwrap());
    }

    #[test]
    fn bind_typo_is_unknown_option() {
        let err = run(&[".", "--bindfoo", "0.0.0.0:8000"]).unwrap_err();
        assert!(err.contains("unknown option"));
    }

    #[test]
    fn include_hidden_files_flag_sets_option() {
        let conf = run(&[".", "--include-hidden-files"]).unwrap();
        assert!(conf.include_hidden_files);
    }

    #[test]
    fn long_help_returns_help() {
        assert!(matches!(
            Config::from_args(args(&["--help"])),
            Ok(Command::Help)
        ));
    }

    #[test]
    fn short_help_returns_help() {
        assert!(matches!(
            Config::from_args(args(&["-h"])),
            Ok(Command::Help)
        ));
    }

    #[test]
    fn missing_root_is_error_with_usage() {
        let err = run(&[]).unwrap_err();
        assert!(err.contains("usage"));
    }

    #[test]
    fn unknown_flag_is_error() {
        assert!(run(&[".", "--nope"]).is_err());
    }

    #[test]
    fn bind_without_value_is_error() {
        assert!(run(&[".", "--bind"]).is_err());
    }

    #[test]
    fn invalid_bind_address_is_error() {
        assert!(run(&[".", "--bind", "localhost:7878"]).is_err());
    }

    #[test]
    fn nonexistent_root_is_error() {
        assert!(run(&["/definitely/not/a/real/dir"]).is_err());
    }
}
