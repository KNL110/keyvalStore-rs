use std::io;
use std::net::TcpStream;

mod commands;
mod repl;

fn main() -> io::Result<()> {
    let mut stream = TcpStream::connect("127.0.0.1:4000")?;

    repl::start_repl(&mut stream)?;

    Ok(())
}
