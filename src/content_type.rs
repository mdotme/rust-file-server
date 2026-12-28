use std::path::Path;

pub fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("txt") => "text/plain; charset=utf-8",
        Some("md") => "text/markdown; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_is_utf8_text_html() {
        assert_eq!(
            content_type(Path::new("index.html")),
            "text/html; charset=utf-8"
        );
    }

    #[test]
    fn txt_is_utf8_plain() {
        assert_eq!(
            content_type(Path::new("just a text file.txt")),
            "text/plain; charset=utf-8"
        );
    }

    #[test]
    fn markdown_is_utf8_text() {
        assert_eq!(
            content_type(Path::new("README.md")),
            "text/markdown; charset=utf-8"
        );
    }

    #[test]
    fn png_is_image() {
        assert_eq!(
            content_type(Path::new("cfa34ae8-1563-4e17-8777-d3857565d188.png")),
            "image/png"
        );
    }

    #[test]
    fn jpeg_is_image() {
        assert_eq!(
            content_type(Path::new("1b34eb5d-ebd7-41d2-98ff-22468a84b6e4.jpg")),
            "image/jpeg"
        );
        assert_eq!(
            content_type(Path::new("1b34eb5d-ebd7-41d2-98ff-22468a84b6e4.jpeg")),
            "image/jpeg"
        );
    }

    #[test]
    fn other_is_octet_stream() {
        assert_eq!(
            content_type(Path::new("randomfile")),
            "application/octet-stream"
        );
        assert_eq!(
            content_type(Path::new("script.sh")),
            "application/octet-stream"
        );
        assert_eq!(
            content_type(Path::new("program.exe")),
            "application/octet-stream"
        );
    }
}
