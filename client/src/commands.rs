use std::io::{self, Write};
use std::net::TcpStream;

use protocol::{Command, Response, read_response};

pub fn send_command(stream: &mut TcpStream, command: Command) -> io::Result<()> {
    let frame = match command.encode() {
        Ok(frame) => frame,
        Err(e) => {
            eprintln!("Cannot encode command: {e}");
            return Ok(());
        }
    };
    stream.write_all(&frame)?;

    let response = read_response(stream)?.ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "Server closed before replying",
        )
    })?;

    match response {
        Response::Ok => println!("OK"),
        Response::Pong => println!("PONG"),
        Response::Nil => println!("(nil)"),
        Response::Value(value) => println!("{}", String::from_utf8_lossy(&value)),
        Response::Error(message) => println!("{message}"),
    }

    Ok(())
}
