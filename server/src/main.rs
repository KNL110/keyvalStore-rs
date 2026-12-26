use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, RwLock};
use std::thread;

use protocol::read_request;
use server::commands::handle_command;
use server::store::{SharedStore, Store};

fn handle_client(mut stream: TcpStream, store: SharedStore) {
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
        handle_command(command, &store);
    }
}

fn main() {
    let ip = "127.0.0.1";
    let port = "4000";
    let listener = TcpListener::bind(format!("{}:{}", ip, port)).unwrap();

    println!("Hello, world!, redis running at {}:{}", ip, port);

    let store: SharedStore = Arc::new(RwLock::new(Store::new()));

    let mut i: u64 = 0;
    loop {
        let (stream, client_addr) = listener.accept().unwrap();
        println!("Client {i} connected from: {}", client_addr);

        let store = Arc::clone(&store);
        thread::spawn(move || {
            handle_client(stream, store);
        });
        i += 1;
    }
}
