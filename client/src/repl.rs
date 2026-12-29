use std::io::{self, Write};
use std::net::TcpStream;

use crate::commands;
use protocol::{Command, Get, Ping, Set};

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

fn handle_command(input: &str, stream: &mut TcpStream) -> io::Result<()> {
    let (name, args) = input.split_once(char::is_whitespace).unwrap_or((input, ""));
    let args = args.trim_start();

    let command = match name.to_ascii_uppercase().as_str() {
        "PING" if args.is_empty() => Command::Ping(Ping),
        "GET" if !args.is_empty() && !args.contains(char::is_whitespace) => Command::Get(Get {
            key: args.as_bytes().to_vec(),
        }),
        "SET" => {
            let Some((key, value)) = args.split_once(char::is_whitespace) else {
                println!("Usage: SET <key> <value>");
                return Ok(());
            };
            Command::Set(Set {
                key: key.as_bytes().to_vec(),
                value: value.trim_start().as_bytes().to_vec(),
            })
        }
        "GET" | "PING" => {
            println!("Usage: GET <key> or PING");
            return Ok(());
        }
        _ => {
            println!("Unknown command: {name}");
            return Ok(());
        }
    };

    commands::send_command(stream, command)
}
