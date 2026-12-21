use std::env;
use std::net::{SocketAddr, TcpListener};
use std::path::PathBuf;
use std::thread;

use burhan_web_host::handle_connection;

fn main() {
    if let Err(error) = run() {
        eprintln!("burhan-web: {error}");
        std::process::exit(2);
    }
}

fn run() -> Result<(), String> {
    let mut bind = "127.0.0.1:3000".to_string();
    let mut app = PathBuf::from("examples/hello.burhan");
    let mut engine = env::var("BURHAN_BIN").unwrap_or_else(|_| "burhan".to_string());
    let mut args = env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--bind" => bind = args.next().ok_or("--bind requires ADDRESS")?,
            "--app" => app = PathBuf::from(args.next().ok_or("--app requires FILE")?),
            "--engine" => engine = args.next().ok_or("--engine requires EXECUTABLE")?,
            "-h" | "--help" => {
                println!("Burhan-Web 0.1.0\n\nUsage: burhan-web [--bind ADDRESS] [--app FILE] [--engine EXECUTABLE]\n\nBURHAN_BIN may be set instead of --engine. The engine must accept: run APP_FILE.");
                return Ok(());
            }
            other => return Err(format!("unknown argument: {other} (try --help)")),
        }
    }

    if !app.is_file() {
        return Err(format!("Burhan app not found: {}", app.display()));
    }
    let address: SocketAddr = bind
        .parse()
        .map_err(|error| format!("invalid bind address '{bind}': {error}"))?;
    let listener =
        TcpListener::bind(address).map_err(|error| format!("could not bind {address}: {error}"))?;
    println!(
        "LISTENING {}",
        listener.local_addr().map_err(|error| error.to_string())?
    );

    for incoming in listener.incoming() {
        match incoming {
            Ok(stream) => {
                let engine = engine.clone();
                let app = app.clone();
                thread::spawn(move || {
                    if let Err(error) = handle_connection(stream, &engine, &app) {
                        eprintln!("Burhan-Web socket error: {error}");
                    }
                });
            }
            Err(error) => eprintln!("Burhan-Web accept error: {error}"),
        }
    }
    Ok(())
}
