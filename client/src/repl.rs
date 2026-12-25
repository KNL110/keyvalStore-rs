use std::io::{self, Write};
use std::net::TcpStream;

use crate::commands;

pub fn start_repl(stream: &mut TcpStream) -> io::Result<()> {
    println!("Connected to server");

    loop {
        print!("127.0.0.1:4000> ");
        io::stdout().flush()?;

        let mut input = String::new();

        let n = io::stdin().read_line(&mut input)?;

        if n == 0 {
            break;
        }

        let input = input.trim();

        if input.is_empty() {
            continue;
        }
        if input.eq_ignore_ascii_case("QUIT") {
            println!("Exiting REPL");
            break;
        }
        handle_command(input, stream)?;
    }
    Ok(())
}

fn handle_command(command: &str, stream: &mut TcpStream) -> io::Result<()> {
    match command.to_ascii_uppercase().as_str() {
        "PING" => commands::ping(stream)?,
        "QUIT" => {
            println!("Exiting REPL");
            return Ok(());
        }
        _ => {
            println!("Unknown command: {}", command);
        }
    }
    Ok(())
}
