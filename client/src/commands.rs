use std::io::{self, Read, Write};
use std::net::TcpStream;

use protocol::{Command, Ping};

pub fn ping(stream: &mut TcpStream) -> io::Result<()> {
    let command = Command::Ping(Ping);

    stream.write_all(&command.encode())?;

    let mut response = [0u8; 4];

    stream.read_exact(&mut response)?;

    println!("Response: {}", String::from_utf8_lossy(&response));

    Ok(())
}