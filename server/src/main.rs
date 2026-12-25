use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

use protocol::Opcode;

fn handle_client(mut stream: TcpStream, client_id: u8) {
    let mut buffer = [0u8; 1];

    loop {
        let n = match stream.read(&mut buffer) {
            Ok(n) => n,
            Err(_) => break,
        };

        if n == 0 {
            break;
        }

        match Opcode::try_from(buffer[0]) {
            Ok(Opcode::Ping) => {
                println!("PING received from client {client_id}");
                stream.write_all(b"PONG").unwrap();
            }

            Ok(opcode) => {
                println!("Unimplemented command: {:?}", opcode);
                break;
            }

            Err(byte) => {
                println!("Invalid opcode: {}", byte);
                break;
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
            handle_client(stream, i);
        });
        i += 1;
    }
}
