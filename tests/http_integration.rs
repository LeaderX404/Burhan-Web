use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

fn http_get(address: &str, path: &str) -> String {
    let mut stream = TcpStream::connect(address).expect("connect to local Burhan-Web server");
    stream
        .set_read_timeout(Some(Duration::from_secs(20)))
        .unwrap();
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut response = String::new();
    stream
        .read_to_string(&mut response)
        .expect("read HTTP response");
    response
}

#[test]
fn serves_dynamic_burhan_route_and_middleware_over_local_http() {
    let engine = match std::env::var("BURHAN_BIN") {
        Ok(engine) => engine,
        Err(_) => {
            eprintln!("Skipping live HTTP/Burhan integration: set BURHAN_BIN to an executable accepting 'run APP_FILE'.");
            return;
        }
    };
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let app = root.join("examples/hello.burhan");
    let server_bin =
        std::env::var("CARGO_BIN_EXE_burhan-web").expect("Cargo provides the built server binary");
    let mut server = Command::new(server_bin)
        .arg("--bind")
        .arg("127.0.0.1:0")
        .arg("--app")
        .arg(&app)
        .arg("--engine")
        .arg(&engine)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("start Burhan-Web server");

    let stdout = server.stdout.take().unwrap();
    let mut reader = BufReader::new(stdout);
    let mut listening = String::new();
    reader
        .read_line(&mut listening)
        .expect("read server address");
    let address = listening
        .trim()
        .strip_prefix("LISTENING ")
        .expect("server startup line");

    let dynamic = http_get(address, "/hello/Ahmed");
    assert!(
        dynamic.starts_with("HTTP/1.1 200 OK\r\n"),
        "unexpected response: {dynamic}"
    );
    assert!(dynamic.contains("Content-Type: text/html; charset=utf-8\r\n"));
    assert!(
        dynamic.contains("أهلًا، Ahmed!"),
        "dynamic route parameter missing: {dynamic}"
    );
    assert!(dynamic.contains("X-Powered-By: Burhan-Web\r\n"));

    let escaped = http_get(address, "/hello/%3Cscript%3E");
    assert!(escaped.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(
        escaped.contains("&lt;script&gt;"),
        "HTML parameter was not escaped: {escaped}"
    );
    assert!(
        !escaped.contains("<script>"),
        "unescaped markup reached the response: {escaped}"
    );

    let denied = http_get(address, "/private");
    assert!(
        denied.starts_with("HTTP/1.1 403 Forbidden\r\n"),
        "middleware did not run: {denied}"
    );
    assert!(denied.contains("Forbidden"));

    let missing = http_get(address, "/not-found");
    assert!(
        missing.starts_with("HTTP/1.1 404 Not Found\r\n"),
        "route miss not handled: {missing}"
    );

    let health = http_get(address, "/health");
    assert!(health.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(health.ends_with("\r\n\r\nok\n"));

    let _ = server.kill();
    let _ = server.wait();
}
