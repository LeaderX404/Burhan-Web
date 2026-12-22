use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppResponse {
    pub status: u16,
    pub content_type: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestLine {
    pub method: String,
    pub path: String,
}

pub fn parse_request_line(line: &str) -> Result<RequestLine, &'static str> {
    let mut fields = line.split_whitespace();
    let method = fields.next().ok_or("missing method")?;
    let target = fields.next().ok_or("missing request target")?;
    let version = fields.next().ok_or("missing HTTP version")?;
    if fields.next().is_some() || !(version == "HTTP/1.0" || version == "HTTP/1.1") {
        return Err("malformed request line");
    }
    if !method.chars().all(|c| c.is_ascii_uppercase() || c == '-') {
        return Err("invalid method");
    }
    if !target.starts_with('/') || target.contains('\r') || target.contains('\n') {
        return Err("unsupported request target");
    }
    let raw_path = target.split('?').next().unwrap_or("/");
    let path = decode_path(raw_path)?;
    Ok(RequestLine {
        method: method.to_string(),
        path,
    })
}

fn decode_path(path: &str) -> Result<String, &'static str> {
    let bytes = path.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            if index + 2 >= bytes.len() {
                return Err("malformed percent escape");
            }
            let high = hex_value(bytes[index + 1]).ok_or("malformed percent escape")?;
            let low = hex_value(bytes[index + 2]).ok_or("malformed percent escape")?;
            decoded.push((high << 4) | low);
            index += 3;
        } else {
            decoded.push(bytes[index]);
            index += 1;
        }
    }
    let path = String::from_utf8(decoded).map_err(|_| "request path is not valid UTF-8")?;
    if path.chars().any(char::is_control) {
        return Err("control characters are not allowed in request paths");
    }
    Ok(path)
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

pub fn parse_app_output(output: &[u8]) -> Result<AppResponse, String> {
    let text = std::str::from_utf8(output)
        .map_err(|error| format!("Burhan output is not UTF-8: {error}"))?;
    let mut lines = text.splitn(3, '\n');
    let status = lines
        .next()
        .ok_or("missing status")?
        .trim()
        .parse::<u16>()
        .map_err(|_| "invalid status line".to_string())?;
    if !(100..=599).contains(&status) {
        return Err("status must be between 100 and 599".into());
    }
    let content_type = lines
        .next()
        .ok_or("missing content type")?
        .trim_end_matches('\r')
        .to_string();
    if content_type.is_empty() || content_type.contains('\r') || content_type.contains('\n') {
        return Err("invalid content type".into());
    }
    let body = lines.next().unwrap_or("").to_string();
    Ok(AppResponse {
        status,
        content_type,
        body,
    })
}

pub fn run_burhan(
    engine: &str,
    app: &Path,
    method: &str,
    path: &str,
) -> Result<AppResponse, String> {
    let mut child = Command::new(engine)
        .arg("run")
        .arg(app)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("could not start Burhan engine '{engine}': {error}"))?;
    {
        let stdin = child.stdin.as_mut().ok_or("could not open Burhan stdin")?;
        writeln!(stdin, "{method}")
            .map_err(|error| format!("could not send request method: {error}"))?;
        writeln!(stdin, "{path}")
            .map_err(|error| format!("could not send request path: {error}"))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|error| format!("Burhan process failed: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "Burhan app exited with {}: {}",
            output.status,
            stderr.trim()
        ));
    }
    parse_app_output(&output.stdout)
}

pub fn write_http_response(mut stream: TcpStream, response: AppResponse) -> std::io::Result<()> {
    let content_type =
        if response.content_type.contains('\r') || response.content_type.contains('\n') {
            "text/plain; charset=utf-8"
        } else {
            response.content_type.as_str()
        };
    let reason = reason_phrase(response.status);
    write!(
        stream,
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\nX-Powered-By: Burhan-Web\r\n\r\n",
        response.status,
        reason,
        content_type,
        response.body.len()
    )?;
    stream.write_all(response.body.as_bytes())?;
    stream.flush()
}

pub fn handle_connection(stream: TcpStream, engine: &str, app: &Path) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    let read = reader.by_ref().take(8192).read_line(&mut line)?;
    let response = if read == 0 {
        bad_request("empty request")
    } else {
        match parse_request_line(&line) {
            Ok(request) => match run_burhan(engine, app, &request.method, &request.path) {
                Ok(response) => response,
                Err(error) => {
                    eprintln!("Burhan-Web request failed: {error}");
                    AppResponse {
                        status: 500,
                        content_type: "text/plain; charset=utf-8".into(),
                        body: "Burhan application failed\n".into(),
                    }
                }
            },
            Err(error) => bad_request(error),
        }
    };
    write_http_response(stream, response)
}

fn bad_request(detail: &str) -> AppResponse {
    AppResponse {
        status: 400,
        content_type: "text/plain; charset=utf-8".into(),
        body: format!("Bad Request: {detail}\n"),
    }
}

fn reason_phrase(status: u16) -> &'static str {
    match status {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        500 => "Internal Server Error",
        _ => "OK",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_request_and_drops_query_string() {
        let request = parse_request_line("GET /hello/Ahmed%20Ameen?x=1 HTTP/1.1\r\n").unwrap();
        assert_eq!(
            request,
            RequestLine {
                method: "GET".into(),
                path: "/hello/Ahmed Ameen".into()
            }
        );
    }

    #[test]
    fn rejects_malformed_or_control_percent_escapes() {
        assert!(parse_request_line("GET /bad%2 HTTP/1.1\r\n").is_err());
        assert!(parse_request_line("GET /bad%0Apath HTTP/1.1\r\n").is_err());
    }

    #[test]
    fn rejects_unsupported_request_lines() {
        assert!(parse_request_line("GET https://example.com/ HTTP/1.1\r\n").is_err());
        assert!(parse_request_line("get / HTTP/1.1\r\n").is_err());
        assert!(parse_request_line("GET / HTTP/2\r\n").is_err());
    }

    #[test]
    fn parses_burhan_response_envelope_with_multiline_body() {
        let response = parse_app_output(
            "200\ntext/html; charset=utf-8\n<h1>مرحبا</h1>\n<p>ok</p>\n".as_bytes(),
        )
        .unwrap();
        assert_eq!(response.status, 200);
        assert_eq!(response.content_type, "text/html; charset=utf-8");
        assert_eq!(response.body, "<h1>مرحبا</h1>\n<p>ok</p>\n");
    }

    #[test]
    fn rejects_malformed_burhan_output() {
        assert!(parse_app_output(b"not-a-status\ntext/plain\nbody").is_err());
        assert!(parse_app_output(b"200\n\nbody").is_err());
    }
}
