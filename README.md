# A small CLI program that serves a local directory over HTTP

This is my first [Rust](https://rust-lang.org/) project :) I made it for practice, so the HTTP part (parsing requests, building responses) is written by hand. The only dependency is [tokio](https://docs.rs/tokio/latest/tokio/index.html), for the async runtime.

## Usage

You need Rust 1.85 or newer.

```sh
git clone https://github.com/mdotme/rust-file-server
cd rust-file-server
cargo run -- ./public
```

Replace `./public` with whatever folder you want to serve, then open http://127.0.0.1:7878.

To have it as a normal command, run `cargo install --path .` and then:

```sh
file-server ./public
file-server --bind 0.0.0.0:8000 ./public
file-server --include-hidden-files ~/uploads
```

| Option | |
| --- | --- |
| `--bind <ADDR>` | address to listen on, `127.0.0.1:7878` by default |
| `--include-hidden-files` | also serve dotfiles like `.env` |
| `-h`, `--help` | print help |

`--bind` needs an IP and a port, so `localhost:7878` won't work.

Be careful with `0.0.0.0`: anyone on your network will be able to read the files. There's no HTTPS or any authentication.

## How it works

- If you request a directory, you get its `index.html`. If it doesn't have one, you get a 404, there is no directory listing.
- Files are streamed, not loaded into memory first.
- `..` in the path (also the encoded `%2e%2e`) and symlinks that point outside the folder return 404.
- Dotfiles return 404 too, unless you pass `--include-hidden-files` flag.
- Only `GET` works, other methods get a 501.
- The connection is closed after every response, no keep-alive.
- It knows the content type of html, css, txt, md, png and jpg. Browsers will probably download anything else instead of showing it.

## Tests

```sh
cargo test
```

Most of them are for path resolving, since that's the easiest place to accidentally leak files.

Feel free to point out any issues or improvements that could have been made!

_Psst. You don't want to use it in production since it's not tested in production :)_
