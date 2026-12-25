use std::io::{self, Read, Write};
use std::net::TcpStream;

use protocol::Opcode;

pub fn ping(stream: &mut TcpStream) -> io::Result<()> {
    let opcode = Opcode::Ping as u8;
    stream.write_all(&[opcode])?;

    let mut response = [0u8; 4];
    stream.read_exact(&mut response)?;
    println!("Response: {}", String::from_utf8_lossy(&response));

    Ok(())
}
