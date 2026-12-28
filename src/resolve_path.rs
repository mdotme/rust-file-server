use std::path::{Path, PathBuf};

pub fn resolve_path(root: &Path, request_path: &str, hidden_files: bool) -> Option<PathBuf> {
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
        if segment.contains('\0')
            || segment.contains(':')
            || segment.contains('\\')
            || segment == "."
        {
            return None;
        }

        if segment == ".." || (!hidden_files && segment.starts_with('.')) {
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

    let relative = real.strip_prefix(&root_canonical).ok()?;

    // A symlink points to dotfile in hidden files disabled
    if !hidden_files
        && relative
            .components()
            .any(|c| c.as_os_str().as_encoded_bytes().starts_with(b"."))
    {
        return None;
    }

    if !real.is_file() {
        return None;
    }

    Some(real)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn root() -> PathBuf {
        std::env::current_dir().unwrap()
    }

    /// Creates an empty, uniquely named folder under the system temp dir.
    fn fresh_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("resolve_path_{name}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        // resolve_path returns canonical paths; on macOS the temp dir is behind a symlink.
        dir.canonicalize().unwrap()
    }

    // --- resolving files inside the project root (hidden files off) ---

    #[test]
    fn resolves_plain_file() {
        let root = root();
        assert_eq!(
            resolve_path(&root, "/README.md", false),
            Some(root.join("README.md"))
        );
    }

    #[test]
    fn ignores_query_string() {
        let root = root();
        assert_eq!(
            resolve_path(&root, "/README.md?x=../../etc", false),
            Some(root.join("README.md"))
        );
    }

    #[test]
    fn ignores_fragment() {
        let root = root();
        assert_eq!(
            resolve_path(&root, "/README.md#section", false),
            Some(root.join("README.md"))
        );
    }

    #[test]
    fn rejects_missing_file() {
        assert_eq!(resolve_path(&root(), "/does-not-exist.html", false), None);
    }

    #[test]
    fn rejects_dotfiles_by_default() {
        let dir = fresh_dir("hidden_default");
        fs::write(dir.join(".env"), "KEY=value").unwrap();

        assert_eq!(resolve_path(&dir, "/.env", false), None);
    }

    // --- traversal and encoding attacks ---

    #[test]
    fn rejects_parent_traversal() {
        assert_eq!(resolve_path(&root(), "/../../../etc/passwd", false), None);
    }

    #[test]
    fn rejects_traversal_after_valid_segment() {
        assert_eq!(resolve_path(&root(), "/docs/../../etc", false), None);
    }

    #[test]
    fn rejects_encoded_dot_segments() {
        assert_eq!(
            resolve_path(&root(), "/%2e%2e/%2e%2e/etc/passwd", false),
            None
        );
    }

    #[test]
    fn rejects_encoded_slashes() {
        assert_eq!(
            resolve_path(&root(), "/..%2f..%2fetc%2fpasswd", false),
            None
        );
    }

    #[test]
    fn rejects_null_byte() {
        assert_eq!(resolve_path(&root(), "/%00.txt", false), None);
    }

    #[test]
    fn rejects_windows_drive_prefix() {
        assert_eq!(resolve_path(&root(), "/C:/Windows/win.ini", false), None);
    }

    #[test]
    fn rejects_backslash_in_segment() {
        assert_eq!(resolve_path(&root(), "/..\\..\\etc", false), None);
    }

    #[test]
    fn rejects_dot_segment() {
        assert_eq!(resolve_path(&root(), "/./README.md", false), None);
    }

    // --- hidden files flag ---

    #[test]
    fn serves_dotfiles_when_enabled() {
        let dir = fresh_dir("hidden_enabled");
        fs::write(dir.join(".env"), "KEY=value").unwrap();

        assert_eq!(resolve_path(&dir, "/.env", true), Some(dir.join(".env")));
    }

    #[test]
    fn rejects_dotdot_even_with_hidden_files_enabled() {
        assert_eq!(resolve_path(&root(), "/../README.md", true), None);
    }

    // --- directories and index.html ---

    #[test]
    fn serves_index_html_for_root() {
        let dir = fresh_dir("index_root");
        fs::write(dir.join("index.html"), "<h1>hi</h1>").unwrap();

        assert_eq!(resolve_path(&dir, "/", false), Some(dir.join("index.html")));
    }

    #[test]
    fn serves_index_html_for_subdirectory() {
        let dir = fresh_dir("index_sub");
        fs::create_dir_all(dir.join("docs")).unwrap();
        fs::write(dir.join("docs/index.html"), "<h1>docs</h1>").unwrap();

        assert_eq!(
            resolve_path(&dir, "/docs/", false),
            Some(dir.join("docs/index.html"))
        );
    }

    #[test]
    fn rejects_directory_without_index() {
        let dir = fresh_dir("no_index");
        fs::create_dir_all(dir.join("empty")).unwrap();

        assert_eq!(resolve_path(&dir, "/empty/", false), None);
    }

    // --- symlinks ---

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_escaping_root() {
        use std::os::unix::fs::symlink;

        let base = std::env::temp_dir().join("resolve_path_symlink_test");
        let _ = fs::remove_dir_all(&base);

        let root = base.join("root");
        let outside = base.join("secret.txt");
        fs::create_dir_all(&root).unwrap();
        fs::write(&outside, "secret").unwrap();
        symlink(&outside, root.join("link.txt")).unwrap();

        assert_eq!(resolve_path(&root, "/link.txt", false), None);

        fs::remove_dir_all(&base).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_to_hidden_file() {
        use std::os::unix::fs::symlink;

        let dir = fresh_dir("symlink_hidden");
        fs::write(dir.join(".env"), "KEY=value").unwrap();
        symlink(dir.join(".env"), dir.join("public.txt")).unwrap();

        assert_eq!(resolve_path(&dir, "/public.txt", false), None);
        assert_eq!(
            resolve_path(&dir, "/public.txt", true),
            Some(dir.join(".env"))
        );
    }
}
