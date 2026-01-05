use std::net::{TcpListener, TcpStream};
use std::io::{self, BufRead, BufReader, Write, Read};
use std::thread;
use std::collections::HashMap;
use std::fs;
use std::path::{PathBuf};
use std::env;
use std::sync::Arc;
use std::fs::File; 

fn main() -> io::Result<()> {
    println!("Logs from your program will appear here!");

    // Parse --directory flag
    let args: Vec<String> = env::args().collect();
    let directory = args
        .windows(2)
        .find(|w| w[0] == "--directory")
        .map(|w| PathBuf::from(&w[1]))
        .unwrap_or_else(|| PathBuf::from("."));

    // Shared, read-only ownership across threads
    let directory = Arc::new(directory);

    let listener = TcpListener::bind("127.0.0.1:4221")?;

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let dir = Arc::clone(&directory);
                thread::spawn(move || {
                    if let Err(e) = handle_client(stream, dir) {
                        eprintln!("connection error: {e}");
                    }
                });
            }
            Err(e) => eprintln!("accept error: {e}"),
        }
    }

    Ok(())
}

fn handle_client(
    mut stream: TcpStream,
    directory: Arc<PathBuf>,
) -> io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);

    // Read request line
    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;
    let request_line = request_line.trim_end();

    let mut parts = request_line.split_ascii_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("");

    // Read headers
    let mut headers = HashMap::new();
    loop {
        let mut line = String::new();
        reader.read_line(&mut line)?;
        if line == "\r\n" || line.is_empty() {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    let content_length = headers
    .get("Content-Length")
    .and_then(|v| v.parse::<usize>().ok())
    .unwrap_or(0);
    let mut body = vec![0; content_length];
    reader.read_exact(&mut body); 

    let (status, content_type, content_length, body) = route_request(method, path, &headers, &directory, body);

    let response = format!(
        "{status}\r\nContent-Type: {}\r\nContent-Length: {}\r\n\r\n{}",
        content_type,
        content_length,
        body
    );

    stream.write_all(response.as_bytes())?;
    Ok(())
}

fn route_request(
    method: &str,
    path: &str,
    headers: &HashMap<String, String>,
    directory: &Arc<PathBuf>,
    body:  Vec<u8> 
) -> (&'static str, String, String,String) {
    match method {
        "GET" => {
            if path == "/" {
            return ("HTTP/1.1 200 OK", String::new(),String::new(),String::new());
        }

        let parts: Vec<&str> = path.trim_start_matches('/').split('/').collect();

        match parts.as_slice() {
            ["echo", value] => (
                "HTTP/1.1 200 OK",
                String::from("text/plain"),
                value.len().to_string(),
                value.to_string()
            ),

            ["user-agent"] => (
                "HTTP/1.1 200 OK",
                String::from("text/plain"),
                headers.get("User-Agent").cloned().unwrap_or_default().len().to_string(), 
                headers.get("User-Agent").cloned().unwrap_or_default(),
            ),

            ["files", filename] => {
                let full_path = directory.join(filename);
                match fs::read_to_string(full_path) {
                    Ok(contents) => ("HTTP/1.1 200 OK",String::from("application/octet-stream"),contents.len().to_string(), contents),
                    Err(_) => ("HTTP/1.1 404 Not Found", String::new(), String::new(), String::new()),
                }
            }

            _ => ("HTTP/1.1 404 Not Found", String::new(), String::new(), String::new()),
            }
        },
        "POST" => {
            let parts: Vec<&str> = path.trim_start_matches('/').split('/').collect();
            match parts.as_slice() {
                ["files", filename] =>  {
                    let full_path = directory.join(filename); 
                    let file = File::create(full_path); 
                    match file {
                        Ok(mut file) => {
                            file.write_all(&body); 
                            ("HTTP/1.1 201 Created", String::new(), String::new(), String::new())
                        },
                        Err(_) =>  {
                            ("HTTP/1.1 404 Not Found", String::new(), String::new(), String::new())
                        }
                    } 
                }
                _ => ("HTTP/1.1 404 Not Found", String::new(), String::new(), String::new()),
            }
        }
        _ => return ("HTTP/1.1 405 Method Not Allowed","text/plain".into(),"0".into(), String::new()),
    }
}
