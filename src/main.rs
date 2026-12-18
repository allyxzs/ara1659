use std::io::{Read, Write};
use std::net::TcpListener;

use ara1659::{demo_json, grafico_svg, health_json, parse_input, result_json, PAGE, PORT, VERSION};

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let head = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        code,
        ctype,
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
}

fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1");
    println!("ARA 1659 Sleep Science Tracker at http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut buf = [0u8; 16384];
        let read = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..read]).to_string();
        let mut parts = req.split_whitespace();
        let method = parts.next().unwrap_or("GET").to_string();
        let path = parts.next().unwrap_or("/").to_string();
        match (method.as_str(), path.as_str()) {
            ("GET", "/") => respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE),
            ("GET", "/api/health") => {
                respond(&mut stream, "200 OK", "application/json", &health_json())
            }
            ("GET", "/api/demo") => {
                respond(&mut stream, "200 OK", "application/json", &demo_json())
            }
            ("POST", "/api/analyze") => {
                let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
                match parse_input(body) {
                    Some(v) => respond(
                        &mut stream,
                        "200 OK",
                        "application/json",
                        &result_json(v[0], v[1], v[2]),
                    ),
                    None => respond(
                        &mut stream,
                        "400 Bad Request",
                        "application/json",
                        "{\"error\":\"invalid JSON input\"}",
                    ),
                }
            }
            _ => respond(
                &mut stream,
                "404 Not Found",
                "application/json",
                "{\"error\":\"not found\"}",
            ),
        }
    }
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut args: Vec<String> = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == "--lang" {
            i += 2;
            continue;
        }
        args.push(raw[i].clone());
        i += 1;
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1659 {}", VERSION),
        "--help" | "-h" | "help" => println!(
            "Usage: ara1659 [demo|analyze <file.json>|grafico [file.svg]|serve|--version] [--lang en|pt|es]"
        ),
        "demo" => {
            println!("ARA 1659 — Sleep Science Tracker (demo, 2026-12-18)");
            println!("{}", demo_json());
        }
        "analyze" => {
            let path = match args.get(1) {
                Some(p) => p,
                None => {
                    eprintln!("usage: ara1659 analyze exemplo/input.json");
                    std::process::exit(2);
                }
            };
            let text = std::fs::read_to_string(path).expect("read input file");
            match parse_input(&text) {
                Some(v) => println!("{}", result_json(v[0], v[1], v[2])),
                None => {
                    eprintln!("invalid JSON input");
                    std::process::exit(1);
                }
            }
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, grafico_svg()).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        other => {
            eprintln!("unknown command: {}", other);
            std::process::exit(2);
        }
    }
}
