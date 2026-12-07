use buku_bahasa_inggris::route_api;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

fn handle_client(mut stream: TcpStream) {
    let mut buffer = [0u8; 4096];
    let bytes_read = match stream.read(&mut buffer) {
        Ok(n) if n > 0 => n,
        _ => return,
    };

    let request_text = String::from_utf8_lossy(&buffer[..bytes_read]);
    let first_line = request_text.lines().next().unwrap_or("GET / HTTP/1.1");
    let raw_target = first_line.split_whitespace().nth(1).unwrap_or("/");

    let mut split = raw_target.splitn(2, '?');
    let path = split.next().unwrap_or("/");
    let query = split.next();

    if path.starts_with("/api") {
        let (status, body) = route_api(path, query);
        let status_text = if status == 200 { "200 OK" } else { "404 Not Found" };
        let response = format!(
            "HTTP/1.1 {}\r\nContent-Type: application/json; charset=utf-8\r\nAccess-Control-Allow-Origin: *\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            status_text,
            body.len(),
            body
        );
        let _ = stream.write_all(response.as_bytes());
        return;
    }

    let html = fs::read_to_string("public/index.html")
        .unwrap_or_else(|_| "<h1>File public/index.html tidak ditemukan</h1>".to_string());

    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        html.len(),
        html
    );
    let _ = stream.write_all(response.as_bytes());
}

fn main() {
    let addr = "0.0.0.0:8080";
    let listener = TcpListener::bind(addr).expect("Gagal menjalankan server di port 8080");
    println!("Buku Bahasa Inggris (Rust Backend) aktif di http://localhost:8080");

    for stream in listener.incoming().flatten() {
        handle_client(stream);
    }
}
