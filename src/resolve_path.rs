use std::path::{Path, PathBuf};

pub fn resolve_path(root: &Path, request_path: &str) -> Option<PathBuf> {
    let mut path = PathBuf::from(root);

    let bytes = request_path.as_bytes();
    let mut decoded: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;

    while let Some(&b) = bytes.get(i) {
        if b == b'%' {
            let hex = bytes.get(i + 1..i + 3)?;
            let s = std::str::from_utf8(hex).ok()?;
            let res = u8::from_str_radix(s, 16).ok()?;
            decoded.push(res);
            i += 3;
            continue;
        }

        if b == b'?' || b == b'#' {
            break;
        }

        decoded.push(b);
        i += 1;
    }

    let decoded = String::from_utf8(decoded).ok()?;

    for segment in decoded.split("/") {
        if segment.starts_with(".") || segment.contains('\0') || segment.contains(':') {
            return None;
        }

        path.push(segment);
    }

    // Lookup for index.html if it's directory
    if path.is_dir() && path.join("index.html").is_file() {
        path.push("index.html");
    }

    let root_canonical = root.canonicalize().ok()?;
    let real = path.canonicalize().ok()?;
    if !real.starts_with(&root_canonical) {
        return None;
    }

    Some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> PathBuf {
        std::env::current_dir().unwrap()
    }

    #[test]
    fn resolves_plain_file() {
        let root = root();
        assert_eq!(
            resolve_path(&root, "/README.md"),
            Some(root.join("README.md"))
        );
    }

    #[test]
    fn rejects_parent_traversal() {
        assert_eq!(resolve_path(&root(), "/../../../etc/passwd"), None);
    }

    #[test]
    fn rejects_traversal_after_valid_segment() {
        assert_eq!(resolve_path(&root(), "/docs/../../etc"), None);
    }

    #[test]
    fn rejects_encoded_dot_segments() {
        assert_eq!(resolve_path(&root(), "/%2e%2e/%2e%2e/etc/passwd"), None);
    }

    #[test]
    fn rejects_encoded_slashes() {
        assert_eq!(resolve_path(&root(), "/..%2f..%2fetc%2fpasswd"), None);
    }

    #[test]
    fn rejects_null_byte() {
        assert_eq!(resolve_path(&root(), "/%00.txt"), None);
    }

    #[test]
    fn rejects_windows_drive_prefix() {
        assert_eq!(resolve_path(&root(), "/C:/Windows/win.ini"), None);
    }

    #[test]
    fn ignores_query_string() {
        let root = root();
        assert_eq!(
            resolve_path(&root, "/README.md?x=../../etc"),
            Some(root.join("README.md"))
        );
    }

    #[test]
    fn ignores_fragment() {
        let root = root();
        assert_eq!(
            resolve_path(&root, "/README.md#section"),
            Some(root.join("README.md"))
        );
    }

    #[test]
    fn rejects_missing_file() {
        assert_eq!(resolve_path(&root(), "/does-not-exist.html"), None);
    }

    #[test]
    fn resolves_index_html_for_directory() {
        assert_eq!(
            resolve_path(&root(), "/tests/fixtures/site/"),
            Some(
                root()
                    .canonicalize()
                    .unwrap()
                    .join("tests/fixtures/site/index.html")
            )
        );
    }

    #[test]
    fn rejects_dotfiles() {
        assert_eq!(resolve_path(&root(), "/.env"), None);
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_escaping_root() {
        use std::os::unix::fs::symlink;

        let base = std::env::temp_dir().join("resolve_path_symlink_test");
        let _ = std::fs::remove_dir_all(&base);

        let root = base.join("root");
        let outside = base.join("secret.txt");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(&outside, "secret").unwrap();
        symlink(&outside, root.join("link.txt")).unwrap();

        assert_eq!(resolve_path(&root, "/link.txt"), None);

        std::fs::remove_dir_all(&base).unwrap();
    }
}
