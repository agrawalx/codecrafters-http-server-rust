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

fn handle_client(mut stream: TcpStream) -> Result<(), io::Error> {

    let mut reader = BufReader::new(stream.try_clone()?); 
    let mut line = String::new(); 
    let _ = reader.read_line(&mut line); 
    let status = match &line[..] {
        "GET / HTTP/1.1\r\n" => "HTTP/1.1 200 OK", 
        _ => "HTTP/1.1 404 Not Found"
    }; 
    let response = format!("{status}\r\n\r\n");
    match stream.write_all(response.as_bytes()) {
        Ok(n) => Ok(()),
        Err(error) => Err(error)
    }
}