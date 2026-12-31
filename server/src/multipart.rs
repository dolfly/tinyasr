//! A minimal `multipart/form-data` parser.
//!
//! OpenAI's `/v1/audio/transcriptions` sends a multipart body whose parts are
//! `file` (binary audio) plus scalar fields (`model`, `language`,
//! `response_format`, ...). We only need to split the body on the boundary and
//! read each part's `Content-Disposition` name, so a full multipart library is
//! unnecessary.

use memchr::memmem::Finder;

/// One part of a multipart body.
#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    pub name: String,
    pub filename: Option<String>,
    pub value: Vec<u8>,
}

/// Parse a `multipart/form-data` body.
///
/// `content_type` is the full `Content-Type` header value, e.g.
/// `multipart/form-data; boundary=----WebKitFormBoundaryXYZ`.
pub fn parse(content_type: &str, body: &[u8]) -> Result<Vec<Field>, String> {
    let boundary = extract_boundary(content_type)
        .ok_or_else(|| "multipart request missing boundary".to_string())?;
    if boundary.is_empty() {
        return Err("multipart boundary is empty".into());
    }

    let marker = format!("--{boundary}").into_bytes();
    let finder = Finder::new(&marker);

    let mut fields = Vec::new();
    let mut idx = match finder.find(body) {
        Some(i) => i + marker.len(),
        None => return Err("no multipart boundary in body".into()),
    };

    loop {
        // `--` right after the boundary = closing delimiter.
        if body.get(idx..idx + 2) == Some(b"--") {
            break;
        }
        // Otherwise the part separator is "\r\n" (tolerate bare "\n").
        if body.get(idx..idx + 2) == Some(b"\r\n") {
            idx += 2;
        } else if body.get(idx..idx + 1) == Some(b"\n") {
            idx += 1;
        }

        let Some(next) = finder.find(&body[idx..]).map(|i| idx + i) else {
            break;
        };

        // Strip the CRLF (or LF) that precedes the next boundary.
        let mut part_end = next;
        if body.get(part_end.saturating_sub(2)..part_end) == Some(b"\r\n") {
            part_end -= 2;
        } else if body.get(part_end.saturating_sub(1)..part_end) == Some(b"\n") {
            part_end -= 1;
        }

        if let Some(field) = parse_part(&body[idx..part_end])? {
            fields.push(field);
        }
        idx = next + marker.len();
    }

    Ok(fields)
}

fn extract_boundary(content_type: &str) -> Option<String> {
    for part in content_type.split(';').skip(1) {
        let part = part.trim();
        if let Some(v) = part.strip_prefix("boundary=") {
            let v = v.trim().trim_matches('"');
            if !v.is_empty() {
                return Some(v.to_string());
            }
        }
    }
    None
}

fn parse_part(part: &[u8]) -> Result<Option<Field>, String> {
    let sep = Finder::new(b"\r\n\r\n")
        .find(part)
        .ok_or("malformed multipart part (no header/body separator)")?;

    let headers = String::from_utf8_lossy(&part[..sep]);
    let value = part[sep + 4..].to_vec();

    let mut name = None;
    let mut filename = None;
    for line in headers.split("\r\n") {
        if let Some(rest) = line
            .strip_prefix("Content-Disposition:")
            .or_else(|| line.strip_prefix("content-disposition:"))
        {
            for piece in rest.split(';') {
                let piece = piece.trim();
                if let Some(v) = piece.strip_prefix("name=") {
                    name = Some(unquote(v));
                } else if let Some(v) = piece.strip_prefix("filename=") {
                    filename = Some(unquote(v));
                }
            }
        }
    }

    let Some(name) = name else {
        // A part without a name carries no form field; skip it.
        return Ok(None);
    };
    Ok(Some(Field {
        name,
        filename,
        value,
    }))
}

fn unquote(s: &str) -> String {
    let s = s.trim();
    if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
        s[1..s.len() - 1].to_string()
    } else {
        s.to_string()
    }
}

/// Look up a field by name and return its raw bytes.
pub fn field_bytes<'a>(fields: &'a [Field], name: &str) -> Option<&'a [u8]> {
    fields
        .iter()
        .find(|f| f.name == name)
        .map(|f| f.value.as_slice())
}

/// Look up a field by name and decode it as UTF-8 text.
pub fn field_text<'a>(fields: &'a [Field], name: &str) -> Option<&'a str> {
    field_bytes(fields, name).and_then(|b| std::str::from_utf8(b).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_body(boundary: &str, parts: &[(&str, &str, &[u8])]) -> Vec<u8> {
        // parts: (name, filename-or-empty, value)
        let mut body = Vec::new();
        for (name, filename, value) in parts {
            body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
            if filename.is_empty() {
                body.extend_from_slice(
                    format!("Content-Disposition: form-data; name=\"{name}\"\r\n\r\n").as_bytes(),
                );
            } else {
                body.extend_from_slice(
                    format!(
                        "Content-Disposition: form-data; name=\"{name}\"; filename=\"{filename}\"\r\nContent-Type: application/octet-stream\r\n\r\n"
                    )
                    .as_bytes(),
                );
            }
            body.extend_from_slice(value);
            body.extend_from_slice(b"\r\n");
        }
        body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
        body
    }

    #[test]
    fn parses_scalar_and_file_fields() {
        let boundary = "----XYZ";
        let body = build_body(
            boundary,
            &[
                ("model", "", b"tinyasr-zh"),
                ("file", "clip.wav", &[0x52, 0x49, 0x46, 0x46, 0x00, 0x01]),
                ("language", "", b"zh"),
            ],
        );
        let ct = format!("multipart/form-data; boundary={boundary}");
        let fields = parse(&ct, &body).unwrap();

        assert_eq!(fields.len(), 3);
        assert_eq!(field_text(&fields, "model"), Some("tinyasr-zh"));
        assert_eq!(field_text(&fields, "language"), Some("zh"));
        let file = fields.iter().find(|f| f.name == "file").unwrap();
        assert_eq!(file.filename.as_deref(), Some("clip.wav"));
        assert_eq!(file.value, &[0x52, 0x49, 0x46, 0x46, 0x00, 0x01]);
    }

    #[test]
    fn binary_payload_survives() {
        // The file bytes include \r\n sequences and arbitrary bytes.
        let boundary = "B";
        let file = vec![0u8, 1, 13, 10, 255, 254, 13, 10, 2];
        let body = build_body(boundary, &[("file", "a.bin", &file)]);
        let fields = parse(&format!("multipart/form-data; boundary={boundary}"), &body).unwrap();
        assert_eq!(field_bytes(&fields, "file"), Some(file.as_slice()));
    }

    #[test]
    fn missing_boundary_errors() {
        assert!(parse("multipart/form-data", b"whatever").is_err());
    }

    #[test]
    fn empty_body_errors() {
        let ct = "multipart/form-data; boundary=X";
        assert!(parse(ct, b"").is_err());
    }
}
