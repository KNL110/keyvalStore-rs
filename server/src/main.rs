use std::io::{Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

use protocol::{Command, read_request};

fn handle_client(mut stream: TcpStream) {
    loop {
        let command = match read_request(&mut stream) {
            Ok(Some(cmd)) => cmd,

            Ok(None) => {
                println!("Client disconnected");
                break;
            }

            Err(e) => {
                eprintln!("Request error: {}", e);
                break;
            }
        };

        match command {
            Command::Ping(_) => {
                if let Err(e) = stream.write_all(b"PONG") {
                    eprintln!("Write error: {}", e);
                    break;
                }
            }

            Command::Set(cmd) => {
                println!("SET: {:?}", cmd);
            }

            Command::Get(cmd) => {
                println!("GET: {:?}", cmd);
            }
        }
    }
}

fn main() {
    let ip = "127.0.0.1";
    let port = "4000";
    let listener = TcpListener::bind(format!("{}:{}", ip, port)).unwrap();

    println!("Hello, world!, redis running at {}:{}", ip, port);
    let mut i: u8 = 0;
    loop {
        let (stream, client_addr) = listener.accept().unwrap();
        println!("Client {i} connected from: {}", client_addr);
        thread::spawn(move || {
            handle_client(stream);
        });
        i += 1;
    }
}
