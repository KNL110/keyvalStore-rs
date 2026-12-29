use std::io::{self, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, RwLock};
use std::thread;

use protocol::read_request;
use server::commands::handle_command;
use server::store::{SharedStore, Store};

fn handle_client(mut stream: TcpStream, store: SharedStore) -> io::Result<()> {
    while let Some(command) = read_request(&mut stream)? {
        let response = handle_command(command, &store);
        stream.write_all(&response.encode()?)?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let ip = "127.0.0.1";
    let port = "4000";
    let listener = TcpListener::bind(format!("{}:{}", ip, port))?;

    println!("Hello, world!, redis running at {}:{}", ip, port);

    let store: SharedStore = Arc::new(RwLock::new(Store::new()));

    let mut i: u64 = 0;
    loop {
        let (stream, client_addr) = listener.accept()?;
        println!("Client {i} connected from: {}", client_addr);

        let store = Arc::clone(&store);
        thread::spawn(move || {
            if let Err(e) = handle_client(stream, store) {
                eprintln!("Client {client_addr} error: {e}");
            }
        });
        i += 1;
    }
}
