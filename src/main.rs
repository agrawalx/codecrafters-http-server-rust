#[allow(unused_imports)]
use std::net::TcpListener;
use std::thread; 
use std::{io::{BufReader, Write, BufRead, self}, net::TcpStream};
fn main() -> Result<(), io::Error> {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");

    // TODO: Uncomment the code below to pass the first stage
    //
    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();
    
    for stream in listener.incoming() {
        match stream {
            Ok(_stream) => {
                println!("accepted new connection");
                thread::spawn(|| handle_client(_stream));
            }
            Err(e) => {
                eprintln!("error: {e}");
            }
        }
    }
    Ok(())
}
fn get_path_params(path: &str) -> Option<&str> {
    let params: Vec<&str> = path.split("/").collect();
    if params.len() == 3 && params[1] == "echo" {
        return Some(params[2])
    } else {
        return None
    }
}


fn handle_client(mut stream: TcpStream) -> std::io::Result<()> {

    let mut reader = BufReader::new(stream.try_clone()?); 
    let mut line = String::new(); 
    let _ = reader.read_line(&mut line); 
    let line = line.trim_end(); 
    let mut parts = line.split_ascii_whitespace(); 
    let method = parts.next();
    let path = parts.next(); 
    let mut headers = std::collections::HashMap::new();
    loop {
        let mut header = String::new();
        reader.read_line(&mut header)?;
        if header == "\r\n" || header.is_empty() {
            break;
        }
        if let Some((key, value)) = header.split_once(':') {
            headers.insert(key.trim().to_string(), value.trim().to_string());
        }
    }
    let (status_line, response_body) = if method == Some("GET") {
        if let Some(path) = path {
            if path == "/" {
                ("HTTP/1.1 200 OK", "Welcome!")
            } else if let Some(param) = get_path_params(path) {
                ("HTTP/1.1 200 OK", param)
            } else if path == "/user-agent" {
                ("HTTP/1.1 200 OK", &headers.get("User-Agent").unwrap().clone()[..])
            } else {
                ("HTTP/1.1 404 Not Found", "PATH NOT FOUND")
            }
        } else {
            ("HTTP/1.1 404 Not Found", "PATH NOT FOUND")
        }
    } else {
        ("HTTP/1.1 405 Method Not Allowed", "Method Not Allowed")
    };

    let response = format!(
        "{status_line}\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{}",
        response_body.len(),
        response_body
    );

    stream.write_all(response.as_bytes())?;
    Ok(())
} 
