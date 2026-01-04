#[allow(unused_imports)]
use std::net::TcpListener;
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
                handle_client(_stream);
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
    if params.len() != 2 {
        return None
    } else {
        return Some(params[2])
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

    loop {
        let mut header = String::new();
        reader.read_line(&mut header)?;
        if header == "\r\n" || header.is_empty() {
            break;
        }
    }
    let response_body: String = if let method = Some("GET") {
        if let Some(path) = path {
            if path == "/" {
                "HTTP/1.1 200 OK".to_string()
            }
            else if let Some(params) = get_path_params(path) {
                params.to_string()
            }
            else {
                "PATH NOT FOUND".to_string()
            }
        }
        else {
            "PATH NOT FOUND".to_string()
        }
    } else {
        "Method Not Allowed".to_string()
    };

    let status_line = if response_body == "NOT FOUND" {
        "HTTP/1.1 404 Not Found"
    } else if response_body == "Method Not Allowed" {
        "HTTP/1.1 405 Method Not Allowed"
    } else {
        "HTTP/1.1 200 OK"
    };

    let response = format!{
        "{status_line}\r\nContent-type: text/plain\r\nContent-length: {}\r\n\r\n{}", 
        response_body.len(),
        response_body
    };

    stream.write_all(response.as_bytes())?; 
    Ok(())
} 
